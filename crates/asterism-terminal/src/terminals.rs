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

use crate::{
    agent::{AgentChange, AgentObserver, AgentState, Report, after_report, after_signal},
    pty::{Pty, PtyProcess, SpawnSpec},
    signals::{Signal, SignalReader},
};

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
}

type Observers = Arc<Mutex<Vec<AgentObserver>>>;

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
    context: Mutex<serde_json::Value>,
    observers: Observers,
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
        listeners.retain(|(_, l)| l(&Output::Data(data)));
        drop(listeners);
        let signals = self.signals.lock().unwrap_or_else(|e| e.into_inner()).feed(data);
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
}

impl Terminals {
    pub fn new(pty: Arc<dyn Pty>) -> Self {
        Self { pty, sessions: Mutex::default(), next: AtomicU64::new(1), observers: Observers::default() }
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
            observers: self.observers.clone(),
            ..Shared::default()
        });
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
                exit.notify(&Output::Exit);
            }),
        )?;
        if let Some(cmd) = run.filter(|c| !c.trim().is_empty()) {
            proc.write(format!("{cmd}\r").as_bytes())?;
        }
        sessions.insert(id.clone(), Session { task: task.into(), panel: panel.into(), proc, shared });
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
        if !tail.is_empty() && !listener(&Output::Data(&tail)) {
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

    pub fn write(&self, id: &str, data: &[u8]) -> Result<(), String> {
        self.sessions().get_mut(id).ok_or_else(|| unknown(id))?.proc.write(data)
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
                }
            })
            .collect()
    }

    /// 前面のコマンドを見て、変わったものだけ付けた受け口に知らせる（ADE が低い頻度で呼ぶ）。
    pub fn poll_status(&self) {
        for s in self.sessions().values().filter(|s| !s.shared.exited.load(Ordering::SeqCst)) {
            let now = s.proc.foreground();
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

    /// 設定の文脈（中身は見ない）を覚える。エージェントの状態を知らせるときに一緒に渡す。
    pub fn set_context(&self, id: &str, context: serde_json::Value) -> Result<(), String> {
        let shared = self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone();
        *shared.context.lock().unwrap_or_else(|e| e.into_inner()) = context;
        Ok(())
    }

    /// エージェントのフックからの報告で状態を変える。
    pub fn report(&self, id: &str, report: &Report, message: Option<String>) -> Result<(), String> {
        let shared = self.sessions().get(id).ok_or_else(|| unknown(id))?.shared.clone();
        if let Some(next) = after_report(shared.agent().as_ref(), report, message) {
            shared.set_agent(next);
        }
        Ok(())
    }

    /// 止めて一覧から外す（タブを明示で閉じたとき）。
    pub fn close(&self, id: &str) -> Result<(), String> {
        let mut s = self.sessions().remove(id).ok_or_else(|| unknown(id))?;
        s.proc.hangup();
        s.shared.set_agent(None);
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
                s.shared.set_agent(None);
            }
        }
    }

    /// そのタスクのターミナルを全部止める（タスクの片付け）。
    pub fn close_task(&self, task: &str) {
        let mut sessions = self.sessions();
        let ids: Vec<String> = sessions.iter().filter(|(_, s)| s.task == task).map(|(id, _)| id.clone()).collect();
        for id in ids {
            if let Some(mut s) = sessions.remove(&id) {
                s.proc.hangup();
                s.shared.set_agent(None);
            }
        }
    }

    /// 全部止める（アプリの終了）。
    pub fn close_all(&self) {
        let mut sessions = std::mem::take(&mut *self.sessions());
        sessions.values_mut().for_each(|s| s.proc.hangup());
    }
}

fn unknown(id: &str) -> String {
    format!("ターミナル {id} はありません")
}

/// 末尾のバイト列を文字列にする。先頭の UTF-8 の続きのバイト（文字の途中から切れたもの）は落とす。
pub fn decode_tail(bytes: &[u8]) -> String {
    let start = bytes.iter().take(3).take_while(|b| (**b & 0b1100_0000) == 0b1000_0000).count();
    String::from_utf8_lossy(&bytes[start..]).into_owned()
}
