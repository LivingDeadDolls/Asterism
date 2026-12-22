//! ターミナルのセッションの持ち主。画面の部品が消えても止めない（止めるのは close だけ）。
//! キーはタスクとパネル。同じキーで開き直すと、動いているものに付け直すだけで、コマンドは流さない。

use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use serde::Serialize;

use crate::approval_screen::shows_approval;
use crate::{
    agent::{AgentChange, AgentObserver, AgentState, Report, after_report, after_signal},
    pty::{InputFn, Pty, PtyProcess, ReadyFn, SpawnSpec},
    saved::{AgentSession, RESUMABLE_AGENTS, Resumable, Saved, SavedStore, restored_prelude},
    signals::{Signal, SignalReader},
    subagents::{Subagent, Subagents},
};
use std::time::{Duration, Instant};

/// 待つ口が様子を見る間隔。
const WAIT_POLL: Duration = Duration::from_millis(100);

/// 出力を待った結果。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Waited {
    pub reason: WaitReason,
    /// 待ち始めた後の出力（末尾の上限まで）
    pub output: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WaitReason {
    Pattern,
    Idle,
    Exited,
    Timeout,
}

/// エージェントを待った結果。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AgentWaited {
    #[serde(flatten)]
    pub outcome: AgentOutcome,
    /// 今のターンの数（続けて送って待つときに渡す）
    pub turn: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum AgentOutcome {
    /// ターンが終わって入力待ち
    Done,
    /// 承認待ち（中身があれば message）
    Waiting {
        message: Option<String>,
    },
    /// エージェントが終わった・ターミナルが閉じた
    Ended,
    Timeout,
}

/// 付け直したときに渡す出力の末尾の上限（バイト）。
// shortcut: これより前の出力は付け直すと見えない。スクロールを遡って読むようにするときに、保存か上限の設定を足す
pub const TAIL_BYTES: usize = 256 * 1024;

/// 付けた受け口に届くもの。
pub enum Output<'a> {
    /// 出力（読んだ塊のまま。UTF-8 の文字の途中で切れていることがある）
    Data(&'a [u8]),
    /// 前面のコマンドが変わった（None はシェル自身）
    Status { foreground: Option<String> },
    /// 子が終わった
    Exit,
}

/// 受け口。false を返したら（送り先のウィンドウが閉じた・読み込み直したなど）外す。
pub type Listener = Arc<dyn Fn(&Output) -> bool + Send + Sync>;

/// 受け口を付けた結果。
pub struct Attached {
    /// 外すときの番号
    pub listener: u64,
    /// 付ける前までの出力の末尾（受け口にはもう最初に渡してある）
    pub tail: Vec<u8>,
    /// 今の前面のコマンド（付け直したとき、画面の busy の写しの初期値にする）
    pub foreground: Option<String>,
}

/// タスクのターミナルから起動したプロセスが待ち受けているポート（`terminal.ports`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PortInfo {
    pub port: u16,
    pub pid: u32,
    pub command: String,
    /// 起動したターミナルの ID とパネル
    pub terminal: String,
    pub panel: String,
}

/// 指示を送る先の候補（`agent.targets`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PromptTarget {
    pub terminal: String,
    pub panel: String,
    /// エージェントの名前（前面の claude・codex、起動したコマンド、フックが知らせたもの）
    pub agent: String,
    /// 送れない理由（送れるなら無し）
    pub reason: Option<String>,
}

/// 一覧の 1 行（CLI の `terminal.list`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TerminalInfo {
    pub id: String,
    pub task: String,
    pub panel: String,
    pub pid: Option<u32>,
    pub foreground: Option<String>,
    /// シェルの中で何かが動いている途中か（前面がシェル自身でない）
    pub busy: bool,
    pub exited: bool,
    /// 中で動いているエージェントの TUI の状態（分からなければ無し）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentState>,
    /// 中で動いているエージェントのセッション（フックで分かったもの）
    #[serde(rename = "agentSession", skip_serializing_if = "Option::is_none")]
    pub agent_session: Option<AgentSession>,
    /// 中で動いているエージェントが起動したサブエージェント（フックで分かったもの。古い順）
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subagents: Vec<Subagent>,
}

type Observers = Arc<Mutex<Vec<AgentObserver>>>;

/// サブエージェントの一覧が変わったときに呼ばれる口（引数はターミナルとタスク）。
pub type SubagentObserver = Arc<dyn Fn(&str, &str) + Send + Sync>;
type SubagentObservers = Arc<Mutex<Vec<SubagentObserver>>>;

/// 前面に出たエージェントの名前（npm で入れた CLI や Node で書いたエージェントは、起動したコマンドの名前ではなく node になる）。
/// 覚えるのは、起動した後と、エージェントの TUI が状態を知らせ始めた（起動し直した）後に、最初に前面に出たシェル以外のもの。
/// 前面が別のものに変わったら（シェルに戻った・別のものが出た）忘れ、後から起動した node の REPL や vim は覚え直さない。
/// 覚える前にシェルがプロンプトで待ち続けたら（起動できなかった・すぐ終わった。`PROMPT_SETTLE`）、覚えるのをやめ、起動したもの（`launched`）も忘れる。
/// 起動したものと覚えたものは、初めて前面に出たときのプロセス（名前とプロセスグループ、`bound`）に結び付け、
/// それが前面から去ったら（Ctrl-Z でシェルに戻ったときも）両方とも忘れる（前面を見ない間に終わり、同じ名前の node の REPL に替わっていても送らない）。
/// 忘れた後は、エージェントが状態を知らせ始めたら覚え直す（`set_agent`）。
// shortcut: `env X=1 node …` のように exec を重ねるものや、rc の中で前面に出たものを先に覚えると、エージェントの名前と合わずに断る側に倒れる
// （先に覚えたものが去ると、起動したものも一緒に忘れる）。困るようなら、起動の行を書いた後に最初に前面に出たグループだけを見る
#[derive(Default)]
struct AgentFront {
    name: Option<String>,
    /// 次に前面に出たものを覚える
    armed: bool,
    /// 覚える前に、シェルがプロンプトで待っているのを見始めた時刻
    prompt_since: Option<Instant>,
    /// エージェントとして起動したときの、前面に出るコマンド名（`terminal.open` の `agent`）。そのプロセスが終わったら None
    launched: Option<String>,
    /// 起動したもの・覚えたものが前面に出たときの、名前とプロセスグループ（グループが分からない PTY では None）
    bound: Option<(String, Option<u32>)>,
}

/// シェルがプロンプトで待つのがこれだけ続いたら、起動したものは終わったとみなす（起動した直後の、プロンプトが起動のコマンドを
/// 読む前の一瞬と取り違えないように）
const PROMPT_SETTLE: Duration = Duration::from_millis(500);

#[derive(Default)]
struct Shared {
    id: String,
    task: String,
    panel: String,
    tail: Mutex<VecDeque<u8>>,
    listeners: Mutex<Vec<(u64, Listener)>>,
    exited: AtomicBool,
    status: Mutex<Option<String>>,
    signals: Mutex<SignalReader>,
    agent: Mutex<Option<AgentState>>,
    /// 中で動いているエージェントのセッション（フックで分かったもの）
    agent_session: Mutex<Option<AgentSession>>,
    subagents: Mutex<Subagents>,
    subagent_observers: SubagentObservers,
    /// エージェントが入力待ち（Idle）になった時刻（休止の判定に使う）
    idle_since: Mutex<Option<Instant>>,
    /// 前に動いていたエージェント（新しく起動したときに残した出力から）。画面が「再開」を出す
    resumable: Mutex<Option<Resumable>>,
    /// 今までに出力したバイト数（待つ口が、待ち始めた後の出力だけを見るため）
    written: AtomicU64,
    /// 最後に出力した時刻（出力が止まるまで待つため。無ければまだ何も出していない）
    last_output: Mutex<Option<Instant>>,
    /// 作業した後にエージェントが入力待ち（Idle）になった回数（ターンの数。送った直後の Idle を「終わった」と取り違えないため）
    turns: AtomicU64,
    /// 前の入力待ちの後に作業中（Working）になった（起動した直後・信頼の確認の後の入力待ちをターンに数えないため）
    worked: AtomicBool,
    /// エージェントがいて、終わった（次にエージェントが現れるまで）
    agent_ended: AtomicBool,
    context: Mutex<serde_json::Value>,
    /// エージェントとして起動したときの、前面に出るコマンド名（送り先の一覧に出す。前面と比べるのは `AgentFront::launched`）
    launched_agent: Mutex<Option<String>>,
    /// シェルを起動したときの作業フォルダ（文脈の `cwd`）
    cwd: String,
    /// 前面に出たエージェントの名前（`write_to_agent` が前面と比べる）
    agent_front: Mutex<AgentFront>,
    /// 今のエージェントが承認待ちを知らせる手段を持つ（フックが届いた・OSC 7501 を読んだ）。無ければ `write_to_agent` は書かない
    status_known: AtomicBool,
    /// シェルのコマンド名（前面がこれのときは、fork から exec までのあいだの古い名前かもしれないので覚えない）
    shell: String,
    observers: Observers,
    /// 一覧から外した（閉じた・休止した）。後から届く出力の合図で状態を生き返らせない
    closed: AtomicBool,
}

/// 待つ口が付けた受け口を、待ち終わったら外す
struct Unwatch {
    shared: Arc<Shared>,
    listener: u64,
}

impl Drop for Unwatch {
    fn drop(&mut self) {
        self.shared.listeners.lock().unwrap_or_else(|e| e.into_inner()).retain(|(n, _)| *n != self.listener);
    }
}

impl Shared {
    fn push(&self, data: &[u8]) {
        // 付け直し（attach）と取り違えないよう、受け口の一覧のロックを持ったまま末尾に足して配る
        let mut listeners = self.listeners.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut tail = self.tail.lock().unwrap_or_else(|e| e.into_inner());
            tail.extend(data);
            let over = tail.len().saturating_sub(TAIL_BYTES);
            tail.drain(..over);
        }
        self.written.fetch_add(data.len() as u64, Ordering::SeqCst);
        *self.last_output.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        listeners.retain(|(_, l)| l(&Output::Data(data)));
        drop(listeners);
        if self.closed.load(Ordering::SeqCst) {
            return;
        }
        let signals = {
            let mut reader = self.signals.lock().unwrap_or_else(|e| e.into_inner());
            let signals = reader.feed(data);
            if std::mem::take(&mut reader.saw_status) {
                self.status_known.store(true, Ordering::SeqCst);
            }
            signals
        };
        // 同じ塊の中の通知の文（OSC 9）は、続く「待ち」の文として使う（Codex は 7501 の blocked と OSC 9 を並べて出す）
        let notice = signals.iter().find_map(|s| if let Signal::Notice(n) = s { Some(n.clone()) } else { None });
        for signal in &signals {
            let next = after_signal(self.agent().as_ref(), signal, notice.as_deref());
            if let Some(next) = next {
                self.set_agent(Some(next));
            }
        }
    }

    fn agent(&self) -> Option<AgentState> {
        self.agent.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// 状態を変え、見ている口に知らせる。
    fn set_agent(&self, state: Option<AgentState>) {
        let before = std::mem::replace(&mut *self.agent.lock().unwrap_or_else(|e| e.into_inner()), state.clone());
        if before == state {
            return;
        }
        *self.idle_since.lock().unwrap_or_else(|e| e.into_inner()) =
            (state == Some(AgentState::Idle)).then(Instant::now);
        // いなくなったら戻す（同じターミナルで起動し直した直後の入力待ちを、ターンに数えない）
        if matches!(state, Some(AgentState::Working) | None) {
            self.worked.store(state.is_some(), Ordering::SeqCst);
        }
        if state == Some(AgentState::Idle) && self.worked.swap(false, Ordering::SeqCst) {
            self.turns.fetch_add(1, Ordering::SeqCst);
        }
        self.agent_ended.store(state.is_none() && before.is_some(), Ordering::SeqCst);
        // エージェントが現れた（起動し直した）。まだ名前を覚えていなければ、今の前面を覚える
        if before.is_none() && state.is_some() {
            let mut front = self.agent_front.lock().unwrap_or_else(|e| e.into_inner());
            if front.name.is_none() {
                front.armed = true;
                front.prompt_since = None;
            }
        }
        if state.is_none() {
            self.status_known.store(false, Ordering::SeqCst);
            *self.agent_session.lock().unwrap_or_else(|e| e.into_inner()) = None;
            // SessionEnd が来ない終わり方（強制終了など）でも、動作中のサブエージェントを終わりにする
            self.subagent_hook("SessionEnd", &serde_json::Value::Null);
        }
        let change = AgentChange {
            terminal: self.id.clone(),
            task: self.task.clone(),
            panel: self.panel.clone(),
            state,
            before,
            context: self.context.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        };
        let observers = self.observers.lock().unwrap_or_else(|e| e.into_inner()).clone();
        observers.iter().for_each(|o| o(&change));
    }

    /// サブエージェントの一覧を変え、変わったら見ている口に知らせる。
    fn subagent_hook(&self, event: &str, input: &serde_json::Value) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        if self.subagents.lock().unwrap_or_else(|e| e.into_inner()).hook(event, input, now) {
            // 子が始まった・終わったら、使っていない時間を数え直す（親が子の結果を受け取る前に休止しないように）
            if let Some(since) = self.idle_since.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                *since = Instant::now();
            }
            let observers = self.subagent_observers.lock().unwrap_or_else(|e| e.into_inner()).clone();
            observers.iter().for_each(|o| o(&self.id, &self.task));
        }
    }

    /// 前面を見るたびに呼ぶ。前面に出たエージェントの名前を覚える・忘れる（`AgentFront`）。起動のコマンドなしで開いた
    /// ターミナル（開き直した後・「再開」・手で起動）でも、エージェントが状態を知らせ始めたら覚える
    fn see_front(&self, now: Option<&str>, group: Option<u32>, line_editor_ready: impl FnOnce() -> bool) {
        let mut front = self.agent_front.lock().unwrap_or_else(|e| e.into_inner());
        // 結び付けたプロセスが前面から去った（シェルに戻った・別のものが出た・同じ名前の別のプロセスに替わった）
        if front.bound.as_ref().is_some_and(|(name, g)| now != Some(name.as_str()) || group != *g) {
            front.bound = None;
            front.launched = None;
            front.name = None;
        }
        if front.name.as_deref() != now {
            front.name = None;
        }
        match now {
            // シェルがプロンプトで待ち続けている: 起動したものは終わった（起動できなかった）。この後に利用者が起動したものは覚えない
            None if front.armed && line_editor_ready() => {
                let since = *front.prompt_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= PROMPT_SETTLE {
                    front.armed = false;
                    front.launched = None;
                }
                return;
            }
            Some(now) if front.armed && front.name.is_none() && now != self.shell => {
                front.name = Some(now.to_string());
                front.armed = false;
            }
            _ => {}
        }
        if let Some(now) = now
            && front.bound.is_none()
            && (front.name.as_deref() == Some(now) || front.launched.as_deref() == Some(now))
        {
            front.bound = Some((now.to_string(), group));
        }
        front.prompt_since = None;
    }

    /// 一覧から外すときに呼ぶ。エージェントはいなくなったものとし、この後の合図は読まない
    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.set_agent(None);
    }

    fn notify(&self, out: &Output) {
        self.listeners.lock().unwrap_or_else(|e| e.into_inner()).retain(|(_, l)| l(out));
    }
}

struct Session {
    task: String,
    panel: String,
    proc: Box<dyn PtyProcess>,
    shared: Arc<Shared>,
}

pub struct Terminals {
    pty: Arc<dyn Pty>,
    sessions: Mutex<BTreeMap<String, Session>>,
    next: AtomicU64,
    observers: Observers,
    subagent_observers: SubagentObservers,
    /// アプリを閉じたとき・休止したときに出力を残す先（無ければ残さない）
    store: Mutex<Option<Arc<dyn SavedStore>>>,
}

impl Terminals {
    pub fn new(pty: Arc<dyn Pty>) -> Self {
        Self {
            pty,
            sessions: Mutex::default(),
            next: AtomicU64::new(1),
            observers: Observers::default(),
            subagent_observers: SubagentObservers::default(),
            store: Mutex::default(),
        }
    }

    /// 出力を残す先を付ける（ADE が起動時に。テストと CLI の core では付けない）
    pub fn set_store(&self, store: Arc<dyn SavedStore>) {
        *self.store.lock().unwrap_or_else(|e| e.into_inner()) = Some(store);
    }

    fn store(&self) -> Option<Arc<dyn SavedStore>> {
        self.store.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// 残すもの: 出力の末尾と、中で動いているエージェント（フックで分かったセッションか、前面のコマンド名）
    fn saved_of(s: &Session, hibernated: bool) -> Saved {
        let tail: Vec<u8> = s.shared.tail.lock().unwrap_or_else(|e| e.into_inner()).iter().copied().collect();
        let foreground = if s.shared.exited.load(Ordering::SeqCst) { None } else { s.proc.foreground() };
        let agent = s
            .shared
            .agent_session
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .or_else(|| {
                foreground
                    .filter(|f| RESUMABLE_AGENTS.contains(&f.as_str()))
                    .map(|agent| AgentSession { agent, id: None })
            })
            // 戻したが「再開」を押さずにまた閉じたときも、前のセッションを残す（押すか × で消すまで）
            .or_else(|| s.shared.resumable.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|r| r.agent.clone()));
        Saved { text: decode_tail(&tail), agent, hibernated }
    }

    /// 残した出力（あれば）。読んでも消さない
    pub fn saved(&self, task: &str, panel: &str) -> Option<Saved> {
        self.store()?.get(task, panel)
    }

    /// エージェントのセッションを覚える（フックの `session_id`）。再開と休止に使う。フックが届いたので、承認待ちも分かる
    pub fn set_agent_session(&self, id: &str, session: AgentSession) -> Result<(), String> {
        let shared = self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone();
        *shared.agent_session.lock().unwrap_or_else(|e| e.into_inner()) = Some(session);
        shared.status_known.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// 入力待ちのまま `after` より長く使っていないエージェントを止める（休止）。止めたものの ID を返す。
    /// 止めるのは、セッション ID が分かっていて（再開できる）、前面がそのエージェント自身のときだけ（ほかの作業を止めない）。
    /// 出力とセッションは残し、画面は「再開」を出す。
    pub fn hibernate_idle(&self, after: Duration) -> Vec<String> {
        let mut sessions = self.sessions();
        let idle: Vec<String> = sessions
            .iter()
            .filter(|(_, s)| {
                let since = *s.shared.idle_since.lock().unwrap_or_else(|e| e.into_inner());
                let session = s.shared.agent_session.lock().unwrap_or_else(|e| e.into_inner()).clone();
                !s.shared.exited.load(Ordering::SeqCst)
                    && s.shared.agent() == Some(AgentState::Idle)
                    && since.is_some_and(|t| t.elapsed() >= after)
                    // shortcut: 裏の子の SubagentStop が来ないままだと、SessionEnd まで休止しない。困ったら子に期限を付ける
                    && !s.shared.subagents.lock().unwrap_or_else(|e| e.into_inner()).running()
                    && session
                        .is_some_and(|a| a.id.is_some() && s.proc.foreground().as_deref() == Some(a.agent.as_str()))
            })
            .map(|(id, _)| id.clone())
            .collect();
        // 残す先が無い・書けないものは止めない（止めると出力と再開の手がかりを失う）
        let Some(store) = self.store() else { return vec![] };
        let mut stopped = vec![];
        for id in idle {
            let Some(s) = sessions.get(&id) else { continue };
            if let Err(e) = store.save(&s.task, &s.panel, &Self::saved_of(s, true)) {
                eprintln!("asterism: 休止しません: {e}");
                continue;
            }
            if let Some(mut s) = sessions.remove(&id) {
                s.proc.hangup();
                s.shared.close();
            }
            stopped.push(id);
        }
        stopped
    }

    /// 残した出力を消す（タブを明示で閉じたとき）
    fn forget(&self, task: &str, panel: &str) {
        if let Some(store) = self.store() {
            store.remove(task, panel);
        }
    }

    /// パネルを指定すればそのパネルの、無ければそのタスクの全部の残した出力を消す（タスクを片付けたとき）
    fn forget_task(&self, task: &str, panel: Option<&str>) {
        match (self.store(), panel) {
            (Some(store), Some(panel)) => store.remove(task, panel),
            (Some(store), None) => store.remove_task(task),
            _ => {}
        }
    }

    fn sessions(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Session>> {
        self.sessions.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// そのタスクとパネルのターミナルを開く。動いているものがあれば、その ID を返すだけ（`run` は流さない）。
    /// 新しく起動したときだけ `run`（エージェントの CLI・ユーザーコマンド）を流す。戻り値は（ID、新しく起動したか）。
    pub fn open(&self, task: &str, panel: &str, spec: &SpawnSpec, run: Option<&str>) -> Result<(String, bool), String> {
        let mut sessions = self.sessions();
        let live = sessions
            .iter()
            .find(|(_, s)| s.task == task && s.panel == panel && !s.shared.exited.load(Ordering::SeqCst));
        if let Some((id, _)) = live {
            return Ok((id.clone(), false));
        }
        // 終わったものが同じキーで残っていれば、新しく起動する前に一覧から外す
        sessions.retain(|_, s| !(s.task == task && s.panel == panel));
        let id = format!("t{}", self.next.fetch_add(1, Ordering::SeqCst));
        let shared = Arc::new(Shared {
            id: id.clone(),
            task: task.into(),
            panel: panel.into(),
            cwd: spec.cwd.to_string_lossy().into_owned(),
            // 文脈を渡されない開き方（CLI）でも、フックは作業フォルダで動かす
            context: Mutex::new(serde_json::json!({ "cwd": spec.cwd.to_string_lossy() })),
            shell: std::path::Path::new(&spec.program)
                .file_name()
                .map(|n| n.to_string_lossy().trim_start_matches('-').to_string())
                .unwrap_or_default(),
            observers: self.observers.clone(),
            subagent_observers: self.subagent_observers.clone(),
            ..Shared::default()
        });
        // 前に残した出力（アプリを閉じた・休止した）を、出力の先頭に写しておく（タブを付け直しても見えるように）。2 回は戻さない
        let restored = self.saved(task, panel);
        if let Some(saved) = restored.clone() {
            shared.tail.lock().unwrap_or_else(|e| e.into_inner()).extend(restored_prelude(&saved.text).into_bytes());
            *shared.resumable.lock().unwrap_or_else(|e| e.into_inner()) =
                saved.agent.map(|agent| Resumable { agent, hibernated: saved.hibernated });
        }
        let (out, exit) = (shared.clone(), shared.clone());
        // エージェントのフックが、どのターミナルからの報告かを書けるように
        let mut spec = spec.clone();
        spec.env.push(("ASTERISM".into(), "1".into()));
        spec.env.push(("ASTERISM_TERMINAL".into(), id.clone()));
        let mut proc = self.pty.spawn(
            &spec,
            Arc::new(move |data| out.push(data)),
            Arc::new(move || {
                exit.exited.store(true, Ordering::SeqCst);
                // エージェントが前面のままシェルごと終わっても、状態を残さない
                exit.set_agent(None);
                exit.notify(&Output::Exit);
            }),
        )?;
        let cmd = run.filter(|c| !c.trim().is_empty()).map(|c| format!("{c}\r"));
        let input = proc.input();
        let ready = proc.line_editor_ready();
        // 書く口が無ければ、今までどおり一覧のロックの中で書く
        if let (Some(cmd), None) = (&cmd, &input) {
            proc.write(cmd.as_bytes())?;
        }
        sessions.insert(id.clone(), Session { task: task.into(), panel: panel.into(), proc, shared });
        drop(sessions);
        // 起動のコマンドは一覧のロックを放してから書く（読まないプログラムに長いコマンドを渡して詰まっても、ほかのターミナルを止めない）。
        // 書けなければ、起動したものを止めて一覧から外す（長いコマンドは下の別のスレッドで書き、書けなくてもシェルは残す）
        // 長いコマンドは、シェルの行エディタが待ち始めるまで別のスレッドで待ってから書く（遅いシェルでも欠けず、待つ間も
        // terminal.* の列を止めない）。書けなければ、シェルは起動のコマンドなしで残る
        if let (Some(cmd), Some(ready), Some(input)) = (&cmd, &ready, &input)
            && cmd.len() >= LONG_LINE
        {
            write_when_ready(input.clone(), ready.clone(), cmd.as_bytes());
        } else if let (Some(cmd), Some(input)) = (cmd, input)
            && let Err(e) = input(cmd.as_bytes())
        {
            if let Some(mut s) = self.sessions().remove(&id) {
                s.proc.hangup();
            }
            return Err(e);
        }
        // 残した出力を消すのは、再開のコマンドを書けて一覧に入れてから（途中で失敗したら、次に開き直したときにまた戻せるように。長いコマンドは書く前に消す）
        if restored.is_some() {
            self.forget(task, panel);
        }
        Ok((id, true))
    }

    /// 受け口を付け、今までの出力の末尾を最初に渡す。今の前面のコマンドも返す。戻り値の番号で外す。
    pub fn attach(&self, id: &str, listener: Listener) -> Option<Attached> {
        let (shared, foreground) = {
            let sessions = self.sessions();
            let s = sessions.get(id)?;
            let exited = s.shared.exited.load(Ordering::SeqCst);
            (s.shared.clone(), if exited { None } else { s.proc.foreground() })
        };
        // 受け口の一覧のロックを持ったまま、末尾をこの受け口に最初に渡してから登録する（新しい出力が末尾より先に届かないように）
        let mut listeners = shared.listeners.lock().unwrap_or_else(|e| e.into_inner());
        let tail: Vec<u8> = shared.tail.lock().unwrap_or_else(|e| e.into_inner()).iter().copied().collect();
        // 空でも渡す（画面は最初に届いたものを「今までの出力」として扱うので、空のときに次の新しい出力と取り違えないように）
        if !listener(&Output::Data(&tail)) {
            return Some(Attached { listener: 0, tail, foreground });
        }
        // 終わった後に付けた受け口には、ここで終わりを渡して登録しない（登録すると、終わりの知らせと二重に届く）
        if shared.exited.load(Ordering::SeqCst) {
            listener(&Output::Exit);
            return Some(Attached { listener: 0, tail, foreground });
        }
        let n = self.next.fetch_add(1, Ordering::SeqCst);
        listeners.push((n, listener));
        Some(Attached { listener: n, tail, foreground })
    }

    /// 受け口を外す（ターミナルは止めない）。
    pub fn detach(&self, id: &str, listener: u64) {
        if let Some(s) = self.sessions().get(id) {
            s.shared.listeners.lock().unwrap_or_else(|e| e.into_inner()).retain(|(n, _)| *n != listener);
        }
    }

    fn shared(&self, id: &str) -> Result<Arc<Shared>, String> {
        Ok(self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone())
    }

    /// 前面で動いているコマンド。シェル自身が前面のとき・シェルが終わったときは None
    pub fn foreground(&self, id: &str) -> Result<Option<String>, String> {
        let sessions = self.sessions();
        let s = sessions.get(id).ok_or_else(|| unknown(id))?;
        Ok(if s.shared.exited.load(Ordering::SeqCst) { None } else { s.proc.foreground() })
    }

    /// エージェントのターンの数（入力待ちになった回数）。送る前に読み、待つときに渡す
    pub fn turns(&self, id: &str) -> Result<u64, String> {
        Ok(self.shared(id)?.turns.load(Ordering::SeqCst))
    }

    /// 出力を待つ（呼んだ後の出力だけを見る。一覧のロックは持たずに待つ）。
    /// `pattern` が出た・`idle` の間なにも出なくなった・シェルが終わった・`timeout` を過ぎた、のどれか早いもので返る
    pub fn wait_output(
        &self,
        id: &str,
        pattern: Option<&str>,
        idle: Option<Duration>,
        timeout: Duration,
    ) -> Result<Waited, String> {
        let shared = self.shared(id)?;
        let (start, began) = (shared.written.load(Ordering::SeqCst), Instant::now());
        // 届いた出力を、その場で文字と照らす（見に行く間に大量の出力が来ると、末尾から文字が押し出されて見逃すため）
        let seen = Arc::new(AtomicBool::new(false));
        let watch = pattern.filter(|p| !p.is_empty()).map(|p| {
            let (needle, seen) = (p.as_bytes().to_vec(), seen.clone());
            // 塊の境目をまたぐ文字のために、前の塊の終わりを残す
            let carry = Mutex::new(Vec::<u8>::new());
            let n = self.next.fetch_add(1, Ordering::SeqCst);
            let listener: Listener = Arc::new(move |o: &Output| {
                let Output::Data(data) = o else { return true };
                let mut c = carry.lock().unwrap_or_else(|e| e.into_inner());
                c.extend_from_slice(data);
                if c.windows(needle.len()).any(|w| w == needle.as_slice()) {
                    seen.store(true, Ordering::SeqCst);
                    return false;
                }
                let over = c.len().saturating_sub(needle.len() - 1);
                c.drain(..over);
                true
            });
            shared.listeners.lock().unwrap_or_else(|e| e.into_inner()).push((n, listener));
            Unwatch { shared: shared.clone(), listener: n }
        });
        loop {
            let since = shared.written.load(Ordering::SeqCst) - start;
            let output = || {
                let tail = shared.tail.lock().unwrap_or_else(|e| e.into_inner());
                let bytes: Vec<u8> = tail.iter().skip(tail.len().saturating_sub(since as usize)).copied().collect();
                decode_tail(&bytes)
            };
            if let Some(p) = pattern.filter(|p| !p.is_empty()) {
                let text = output();
                if seen.load(Ordering::SeqCst) || text.contains(p) {
                    drop(watch);
                    return Ok(Waited { reason: WaitReason::Pattern, output: text });
                }
            }
            if shared.exited.load(Ordering::SeqCst) {
                return Ok(Waited { reason: WaitReason::Exited, output: output() });
            }
            let timed_out = began.elapsed() >= timeout;
            if let Some(idle) = idle {
                let last = shared.last_output.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or(began).max(began);
                // 100ms ごとに見るので両方の期限を過ぎていることがある。そのときは先に来たほうを返す
                if last.elapsed() >= idle && (!timed_out || last + idle <= began + timeout) {
                    return Ok(Waited { reason: WaitReason::Idle, output: output() });
                }
            }
            if timed_out {
                return Ok(Waited { reason: WaitReason::Timeout, output: output() });
            }
            std::thread::sleep(WAIT_POLL);
        }
    }

    /// エージェントを待つ: `after_turn` より後のターンが終わった（入力待ち）・承認待ちになった・終わった・`timeout` を過ぎた。
    /// 起動した直後は状態がまだ無いので、一度エージェントの状態を見るまでは「終わった」としない
    pub fn wait_agent(&self, id: &str, after_turn: u64, timeout: Duration) -> Result<AgentWaited, String> {
        let shared = self.shared(id)?;
        let began = Instant::now();
        let mut seen = shared.agent().is_some();
        loop {
            let turn = shared.turns.load(Ordering::SeqCst);
            let state = shared.agent();
            let outcome = match &state {
                // シェルごと終わったら、エージェントの状態が作業中のまま残っていても終わり
                _ if shared.exited.load(Ordering::SeqCst) => Some(AgentOutcome::Ended),
                Some(AgentState::Waiting { message }) => Some(AgentOutcome::Waiting { message: message.clone() }),
                Some(AgentState::Idle) if turn > after_turn => Some(AgentOutcome::Done),
                None if seen || shared.exited.load(Ordering::SeqCst) || shared.agent_ended.load(Ordering::SeqCst) => {
                    Some(AgentOutcome::Ended)
                }
                _ if began.elapsed() >= timeout => Some(AgentOutcome::Timeout),
                _ => None,
            };
            seen |= state.is_some();
            if let Some(outcome) = outcome {
                return Ok(AgentWaited { outcome, turn });
            }
            std::thread::sleep(WAIT_POLL);
        }
    }

    pub fn write(&self, id: &str, data: &[u8]) -> Result<(), String> {
        self.write_if(id, data, |_| Ok(()))
    }

    /// エージェントの TUI に書く。送れないとき（`prompt_refusal`）は書かずに Err。
    /// `read_screen` なら画面の文字でも承認の画面を見分ける（貼り付けた後の Enter では渡さない。画面に出た自分の文で断らないように）。
    /// 確認は一覧のロックの中で、書く口を取るのと一緒に行う（待たない）
    pub fn write_to_agent(&self, id: &str, data: &[u8], read_screen: bool) -> Result<(), String> {
        self.write_if(id, data, |s| match prompt_refusal(s, read_screen) {
            Some(reason) => Err(reason),
            None => Ok(()),
        })
    }

    /// そのタスクで、エージェントを起動した・エージェントが動いているターミナルと、送れないならその理由（`agent.targets`。画面の送り先の一覧）
    pub fn prompt_targets(&self, task: &str) -> Vec<PromptTarget> {
        let mut targets = self
            .sessions()
            .iter()
            .filter(|(_, s)| s.task == task && !s.shared.exited.load(Ordering::SeqCst))
            .filter_map(|(id, s)| {
                let foreground = s.proc.foreground();
                let launched = s.shared.launched_agent.lock().unwrap_or_else(|e| e.into_inner()).clone();
                let session = s.shared.agent_session.lock().unwrap_or_else(|e| e.into_inner()).clone();
                let agent = foreground
                    .filter(|f| RESUMABLE_AGENTS.contains(&f.as_str()))
                    .or(launched)
                    .or(session.map(|a| a.agent))
                    .or_else(|| s.shared.agent().map(|_| "エージェント".to_string()))?;
                Some(PromptTarget {
                    terminal: id.clone(),
                    panel: s.panel.clone(),
                    agent,
                    reason: prompt_refusal(s, true),
                })
            })
            .collect::<Vec<_>>();
        // 開いた順（t9 → t10）に並べる。一覧は ID の文字列の順で t10 が t9 より前に来る
        targets.sort_by_key(|t| (t.terminal.len(), t.terminal.clone()));
        targets
    }

    /// エージェントとして起動したときの、前面に出るコマンド名を覚える（`write_to_agent` が前面と比べる）。
    /// 起動した後に最初に前面に出たシェル以外のものも、エージェントの名前として覚える（`AgentFront`）
    pub fn set_launched_agent(&self, id: &str, command: String) -> Result<(), String> {
        let shared = self.shared(id)?;
        *shared.launched_agent.lock().unwrap_or_else(|e| e.into_inner()) = Some(command.clone());
        // この時点ではまだシェルが前面（起動の行を書いただけ）。プロセスには初めて前面に出たときに結び付ける（`see_front`）
        *shared.agent_front.lock().unwrap_or_else(|e| e.into_inner()) =
            AgentFront { armed: true, launched: Some(command), ..AgentFront::default() };
        Ok(())
    }

    fn write_if(&self, id: &str, data: &[u8], check: impl Fn(&Session) -> Result<(), String>) -> Result<(), String> {
        let input = {
            let mut sessions = self.sessions();
            let s = sessions.get_mut(id).ok_or_else(|| unknown(id))?;
            check(s)?;
            // 入力待ちのエージェントに打ち始めたら、使っていない時間を数え直す（書きかけの指示ごと休止しないように）
            if let Some(since) = s.shared.idle_since.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                *since = Instant::now();
            }
            match (s.proc.input(), s.proc.line_editor_ready()) {
                // 長い行（再開のコマンドなど）は、シェルが起動の途中なら行エディタを待ってから書く（行の入力のままだと欠ける）。
                // 前面がシェル自身のときだけ（エディタや cat など、行の入力のまま読むプログラムへの貼り付けは待たせない）
                (Some(input), Some(ready)) if data.len() >= LONG_LINE && !ready() && s.proc.foreground().is_none() => {
                    write_when_ready(input, ready, data);
                    return Ok(());
                }
                (Some(input), _) => input,
                (None, _) => return s.proc.write(data),
            }
        };
        // 一覧のロックを放してから書く（書き込みが詰まっても、ほかのターミナルの操作と閉じる操作を止めない）
        input(data)
    }

    pub fn resize(&self, id: &str, cols: u16, rows: u16) -> Result<(), String> {
        self.sessions().get_mut(id).ok_or_else(|| unknown(id))?.proc.resize(cols, rows)
    }

    /// 出力の末尾（最大 `max` バイト）を文字列で。先頭が UTF-8 の文字の途中なら、その端数は落とす。
    pub fn read(&self, id: &str, max: usize) -> Result<String, String> {
        let sessions = self.sessions();
        let tail =
            sessions.get(id).ok_or_else(|| unknown(id))?.shared.tail.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let bytes: Vec<u8> = tail.iter().skip(tail.len().saturating_sub(max)).copied().collect();
        Ok(decode_tail(&bytes))
    }

    /// 名前のうち、ターミナルから起動できるコマンド（調べ方は PTY の adapter が持つ）
    pub fn which(&self, names: &[String]) -> Vec<String> {
        self.pty.which(names)
    }

    pub fn list(&self) -> Vec<TerminalInfo> {
        self.sessions()
            .iter()
            .map(|(id, s)| {
                let exited = s.shared.exited.load(Ordering::SeqCst);
                let foreground = if exited { None } else { s.proc.foreground() };
                TerminalInfo {
                    id: id.clone(),
                    task: s.task.clone(),
                    panel: s.panel.clone(),
                    pid: s.proc.pid(),
                    busy: foreground.is_some(),
                    foreground,
                    exited,
                    agent: s.shared.agent(),
                    agent_session: s.shared.agent_session.lock().unwrap_or_else(|e| e.into_inner()).clone(),
                    subagents: s.shared.subagents.lock().unwrap_or_else(|e| e.into_inner()).list(),
                }
            })
            .collect()
    }

    /// そのタスクのターミナル（のシェルとその子孫）が待ち受けている TCP のポート（番号順。同じポートの IPv4・IPv6 は 1 つ）。
    pub fn ports(&self, task: &str) -> Vec<PortInfo> {
        let roots: Vec<(u32, String, String)> = self
            .sessions()
            .iter()
            .filter(|(_, s)| s.task == task && !s.shared.exited.load(Ordering::SeqCst))
            .filter_map(|(id, s)| Some((s.proc.pid()?, id.clone(), s.panel.clone())))
            .collect();
        if roots.is_empty() {
            return vec![];
        }
        let pids: Vec<u32> = roots.iter().map(|r| r.0).collect();
        let mut out: Vec<PortInfo> = self
            .pty
            .listening(&pids)
            .into_iter()
            .filter_map(|l| {
                let (_, terminal, panel) = roots.iter().find(|r| r.0 == l.root)?;
                Some(PortInfo {
                    port: l.port,
                    pid: l.pid,
                    command: l.command,
                    terminal: terminal.clone(),
                    panel: panel.clone(),
                })
            })
            .collect();
        out.sort_by_key(|p| (p.port, p.pid));
        out.dedup_by_key(|p| (p.port, p.pid));
        out
    }

    /// 前面のコマンドを見て、変わったものだけ付けた受け口に知らせる（ADE が低い頻度で呼ぶ）。
    pub fn poll_status(&self) {
        for s in self.sessions().values().filter(|s| !s.shared.exited.load(Ordering::SeqCst)) {
            let now = s.proc.foreground();
            s.shared.see_front(now.as_deref(), s.proc.foreground_group(), || {
                s.proc.line_editor_ready().is_some_and(|r| r())
            });
            // シェルが前面なら、承認待ちを知らせる手段はもう無い（前面が変わるのを見た後に届いた SessionEnd のフックで立っても下ろす）
            // shortcut: 終わってからこの間隔（1 秒）の間に手で起動し直したものは、前のフックの印を受け継ぐ。困ったらフックの pid と前面を比べる
            if now.is_none() {
                s.shared.status_known.store(false, Ordering::SeqCst);
            }
            let mut last = s.shared.status.lock().unwrap_or_else(|e| e.into_inner());
            if *last != now {
                last.clone_from(&now);
                drop(last);
                // 前面がシェルに戻った = エージェントの TUI は終わった
                if now.is_none() {
                    s.shared.set_agent(None);
                }
                s.shared.notify(&Output::Status { foreground: now });
            }
        }
    }

    /// エージェントの状態が変わったときに呼ぶ口を付ける。
    pub fn observe(&self, observer: AgentObserver) {
        self.observers.lock().unwrap_or_else(|e| e.into_inner()).push(observer);
    }

    /// サブエージェントの一覧が変わったときに呼ぶ口を付ける。
    pub fn observe_subagents(&self, observer: SubagentObserver) {
        self.subagent_observers.lock().unwrap_or_else(|e| e.into_inner()).push(observer);
    }

    /// エージェントのフック（Claude Code の形）でサブエージェントの一覧を変える（`subagents::Subagents::hook`）。
    pub fn subagent_hook(&self, id: &str, event: &str, input: &serde_json::Value) -> Result<(), String> {
        let shared = self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone();
        shared.subagent_hook(event, input);
        Ok(())
    }

    /// 設定の文脈を覚える。エージェントの状態を知らせるときに一緒に渡す（フックはその `cwd` で動く）。
    /// `cwd` はシェルを起動したときの作業フォルダにする（付け直しで渡ってくるフォルダは、タスクをワークツリーへ移した後なら違う）。
    /// `agent` は最初に渡されたもの（起動したプロファイル）のまま（付け直すタブは、CLI の agent.launch で別のプロファイルを起動したことを知らない）
    pub fn set_context(&self, id: &str, mut context: serde_json::Value) -> Result<(), String> {
        let shared = self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone();
        if context.is_null() {
            context = serde_json::json!({});
        }
        let mut current = shared.context.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(c) = context.as_object_mut() {
            c.insert("cwd".into(), shared.cwd.clone().into());
            if let Some(agent) = current.get("agent").filter(|a| !a.is_null()) {
                c.insert("agent".into(), agent.clone());
            }
        }
        *current = context;
        Ok(())
    }

    /// エージェントのフックからの報告で状態を変える。
    pub fn report(&self, id: &str, report: &Report, message: Option<String>) -> Result<(), String> {
        let shared = self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone();
        shared.status_known.store(true, Ordering::SeqCst);
        if let Some(next) = after_report(shared.agent().as_ref(), report, message) {
            shared.set_agent(next);
        }
        Ok(())
    }

    /// 止めて一覧から外す（タブを明示で閉じたとき）。
    pub fn close(&self, id: &str) -> Result<(), String> {
        let mut s = self.sessions().remove(id).ok_or_else(|| unknown(id))?;
        s.proc.hangup();
        s.shared.close();
        self.forget(&s.task, &s.panel);
        Ok(())
    }

    /// そのタスクとパネルのターミナルを止める（画面が開き終わる前にタブを閉じたときなど、ID を知らないとき）。無ければ何もしない。
    pub fn close_panel(&self, task: &str, panel: &str) {
        let mut sessions = self.sessions();
        let ids: Vec<String> =
            sessions.iter().filter(|(_, s)| s.task == task && s.panel == panel).map(|(id, _)| id.clone()).collect();
        for id in ids {
            if let Some(mut s) = sessions.remove(&id) {
                s.proc.hangup();
                s.shared.close();
            }
        }
        drop(sessions);
        self.forget_task(task, Some(panel));
    }

    /// そのタスクのターミナルを全部止める（タスクの片付け）。
    pub fn close_task(&self, task: &str) {
        let mut sessions = self.sessions();
        let ids: Vec<String> = sessions.iter().filter(|(_, s)| s.task == task).map(|(id, _)| id.clone()).collect();
        for id in ids {
            if let Some(mut s) = sessions.remove(&id) {
                s.proc.hangup();
                s.shared.close();
            }
        }
        drop(sessions);
        self.forget_task(task, None);
    }

    /// 全部止める（アプリの終了）。止める前に、出力の末尾と中のエージェントを残す（次に開いたときに戻す）。
    pub fn close_all(&self) {
        let mut sessions = std::mem::take(&mut *self.sessions());
        let store = self.store();
        for s in sessions.values_mut() {
            if let Some(store) = &store
                && let Err(e) = store.save(&s.task, &s.panel, &Self::saved_of(s, false))
            {
                eprintln!("asterism: {e}");
            }
            s.proc.hangup();
        }
    }

    /// 前に動いていたエージェント（「再開」を出すもの）
    pub fn resumable(&self, id: &str) -> Option<Resumable> {
        self.sessions().get(id)?.shared.resumable.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// 「再開」を出さなくする（再開した・要らないと閉じた）
    pub fn clear_resumable(&self, id: &str) -> Result<(), String> {
        let shared = self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone();
        *shared.resumable.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    }
}

/// エージェントの TUI に指示を送れない理由（送れるなら None）。
/// - 前面がエージェント（起動したもの・前面に出たエージェントの名前・claude・codex）でない（終わってシェルやほかのプログラムに戻っていると、
///   指示の文がコマンドとして実行されるため）
/// - 承認待ちかどうかを確かめられない（フックも OSC 7501 も届いていない。手で起動した claude・gemini など）、承認待ち、
///   `read_screen` なら画面に承認の画面が出ている（貼り付けて Enter を送ると、選んでいる答えで答えてしまう）
///
/// 文は送り先のメニューの小さい欄に出すので短くし、内部の ID は入れない
fn prompt_refusal(s: &Session, read_screen: bool) -> Option<String> {
    let foreground = if s.shared.exited.load(Ordering::SeqCst) { None } else { s.proc.foreground() };
    s.shared.see_front(foreground.as_deref(), s.proc.foreground_group(), || {
        s.proc.line_editor_ready().is_some_and(|r| r())
    });
    let (launched, learned) = {
        let front = s.shared.agent_front.lock().unwrap_or_else(|e| e.into_inner());
        (front.launched.clone(), front.name.clone())
    };
    let reason = match foreground {
        None => {
            s.shared.status_known.store(false, Ordering::SeqCst);
            "エージェントが終了し、シェルに戻っています".to_string()
        }
        Some(f)
            if !(launched.as_deref() == Some(f.as_str())
                || learned.as_deref() == Some(f.as_str())
                || RESUMABLE_AGENTS.contains(&f.as_str())) =>
        {
            format!("前面で {f} が実行中です")
        }
        _ if !s.shared.status_known.load(Ordering::SeqCst) => {
            "承認待ちかどうかを確認できないため、送信しません".to_string()
        }
        _ if matches!(s.shared.agent(), Some(AgentState::Waiting { .. })) => "承認待ちのため、送信しません".to_string(),
        _ if read_screen && s.proc.screen().is_some_and(|t| shows_approval(&t)) => {
            "承認の画面が表示されているため、送信しません".to_string()
        }
        _ => return None,
    };
    Some(reason)
}

fn unknown(id: &str) -> String {
    format!("ターミナル {id} が見つかりません")
}

/// 末尾のバイト列を文字列にする。先頭の UTF-8 の続きのバイト（文字の途中から切れたもの）は落とす。
pub fn decode_tail(bytes: &[u8]) -> String {
    let start = bytes.iter().take(3).take_while(|b| (**b & 0b1100_0000) == 0b1000_0000).count();
    String::from_utf8_lossy(&bytes[start..]).into_owned()
}

/// これより長い起動のコマンドは、シェルが行エディタで入力を待つまで書かない（行の入力のままだと、macOS は 1 行 1023 バイトを
/// 超えた分を改行ごと捨て、コマンドが動かない）
const LONG_LINE: usize = 1000;

/// 長い行を、シェルの行エディタが待ち始めてから書く（別のスレッド）。待つ間の入力は止めずにそのまま通す
/// （.zshrc の問いへの答えや Ctrl-C を届けるため）。行の頭に Ctrl-U を付け、待つ間の打ちかけを消してから書く
/// （打ちかけが長い行の前につながって動かないように）
fn write_when_ready(input: InputFn, ready: ReadyFn, line: &[u8]) {
    let line = [b"\x15".as_slice(), line].concat();
    std::thread::spawn(move || {
        wait_for_line_editor(ready.as_ref());
        if let Err(e) = input(&line) {
            eprintln!("asterism: 長い行を書けません: {e}");
        }
    });
}

/// シェルが行の入力を外すまで待つ（最大 30 秒。重い .zshrc でも待ち、行エディタの無いシェルでも止まり続けないように）
fn wait_for_line_editor(ready: &(dyn Fn() -> bool + Send + Sync)) {
    let until = Instant::now() + Duration::from_secs(30);
    while !ready() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
}
