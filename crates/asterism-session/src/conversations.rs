//! エージェントとの会話の持ち主（セッションのキー = タスクの ID など）。画面が付いていなくても動き、記録を書く（書き手はここ 1 か所）。
//! - 発言（`user`）・エージェントの発言（`agent`。ターンか権限の要求の区切りでまとめて 1 行）・ターンの終わり（`turn`）・
//!   エージェントのセッション ID（`acp`。起動し直したら `session/load` に使う）・承認の答え（`resolve`）を記録に足す
//! - 権限は、外から差し込む判定（`Decider`）で決める。判定が「聞く」なら、答え（`answer`）が来るまで待つ（時間切れで許可しない）

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    agent::{AgentEvent, AgentHandle, AgentRuntime, AgentSpec, PermissionAsk, PermissionChoice, Reply},
    log::SessionLog,
};

/// 権限の判定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Allow(String),
    Deny(String),
    /// 人に聞く
    Ask,
}

/// 判定（承認ルール）を差し込む口。`context` は開始時に渡した文脈（リポジトリ・タスク・エージェント）。
pub type Decider = Arc<dyn Fn(&Value, &PermissionAsk) -> Verdict + Send + Sync>;

/// 会話で起きたこと（フックと通知のきっかけ。設定の `hooks.on[].event`・`notifications.rules[].event` と同じ名前）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Happening {
    /// 人に聞く権限の要求が来た（承認ルールで決まったものは入らない）
    ApprovalRequested,
    TurnFinished,
    Error,
}

/// 起きたことを受け取るもの（ADE がフックと通知を差し込む）。引数は (起きたこと, 会話のキー, 会話を始めたときの文脈, 中身)。
/// 呼ぶのは会話の持ち主のロックを放した後。長くかかる処理は受け取る側で別のスレッドに回す。
pub type Observer = Arc<dyn Fn(Happening, &str, &Value, &Value) + Send + Sync>;

/// 答えを待っている権限（CLI の `agent.pending`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PendingInfo {
    pub id: u64,
    pub session: String,
    pub ask: PermissionAsk,
}

/// 受け口（画面のウィンドウ）に届くもの。全セッション分が 1 本で届く。
pub enum ConvMessage<'a> {
    /// 記録に足した行（画面は `session.events` で読んだ行と seq で重ならないようにする）
    Row { session: &'a str, seq: u64, kind: &'a str, entry: &'a Value },
    /// まだ行になっていない発言か思考の塊（`kind` は `agent` か `thought`）
    Chunk { session: &'a str, kind: &'a str, text: &'a str },
    /// ターンの途中か・エージェントが終わったかが変わった
    Status { session: &'a str, running: bool, exited: bool },
}

/// 受け口。false を返したら（送り先のウィンドウが閉じた・読み込み直した）外す。
pub type ConvListener = Arc<dyn Fn(&ConvMessage) -> bool + Send + Sync>;

/// 会話の一覧の 1 行（CLI の `agent.status`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationInfo {
    pub session: String,
    pub agent_session: Option<String>,
    /// ターンの途中か
    pub running: bool,
    pub exited: bool,
    /// 付いている受け口（画面のウィンドウ）の数（全セッションで同じ）
    pub listeners: usize,
}

struct Conversation {
    handle: Box<dyn AgentHandle>,
    context: Value,
    /// 起動した作業フォルダ（タスクを別のワークツリーに関連付け直したら、次の送信で起動し直す）
    cwd: PathBuf,
    agent_session: Option<String>,
    running: bool,
    exited: bool,
    /// まだ記録に書いていないエージェントの発言か思考（`text_kind` は `agent` か `thought`）
    text: String,
    text_kind: &'static str,
    /// `session/load` で戻している途中（エージェントが流し直す過去の会話は、記録にもうあるので書かない）
    replaying: bool,
    /// 起動ごとの番号（止めた直後に同じ名前で起動し直したとき、前のプロセスの遅れたイベントを新しい会話に当てない）
    generation: u64,
}

struct Pending {
    session: String,
    ask: PermissionAsk,
    reply: Reply,
}

pub struct Conversations {
    runtime: Arc<dyn AgentRuntime>,
    log: Arc<Mutex<Box<dyn SessionLog>>>,
    decider: Mutex<Decider>,
    observer: Mutex<Option<Observer>>,
    items: Mutex<BTreeMap<String, Conversation>>,
    pending: Mutex<BTreeMap<u64, Pending>>,
    listeners: Mutex<Vec<(u64, ConvListener)>>,
    next: AtomicU64,
    /// 会話を起動するたびの番号（権限の番号 `next` とは別に数える。権限の番号は同じ会話の中で続けて振るため）
    generations: AtomicU64,
    /// 会話ごとの、止めた起動の番号（止めたプロセスが後から送る失敗・終了を、記録とフックに出さない）
    stopped: Mutex<BTreeMap<String, u64>>,
    me: Weak<Conversations>,
}

/// 何も決めない判定（差し込まれるまでは、全部人に聞く）。
fn ask_everything() -> Decider {
    Arc::new(|_, _| Verdict::Ask)
}

impl Conversations {
    pub fn new(runtime: Arc<dyn AgentRuntime>, log: Arc<Mutex<Box<dyn SessionLog>>>) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            runtime,
            log,
            decider: Mutex::new(ask_everything()),
            observer: Mutex::default(),
            items: Mutex::default(),
            pending: Mutex::default(),
            listeners: Mutex::default(),
            next: AtomicU64::new(1),
            generations: AtomicU64::new(0),
            stopped: Mutex::default(),
            me: me.clone(),
        })
    }

    /// 承認ルールでの判定を差し込む（ADE が設定と asterism-approval でつくる）。
    pub fn set_decider(&self, d: Decider) {
        *self.decider.lock().unwrap_or_else(|e| e.into_inner()) = d;
    }

    /// 起きたこと（権限の要求・ターンの終わり・誤り）を受け取るものを差し込む（ADE がフックと通知をつくる）。
    pub fn set_observer(&self, o: Observer) {
        *self.observer.lock().unwrap_or_else(|e| e.into_inner()) = Some(o);
    }

    fn observe(&self, what: Happening, session: &str, detail: Value) {
        self.observe_in(what, session, None, detail);
    }

    /// `context` が無ければ、始めた会話の文脈を使う（起動に失敗したときは、まだ会話が無いので呼ぶ側が渡す）
    fn observe_in(&self, what: Happening, session: &str, context: Option<&Value>, detail: Value) {
        let observer = self.observer.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(o) = observer {
            let context = match context {
                Some(c) => c.clone(),
                None => self.items().get(session).map(|c| c.context.clone()).unwrap_or(Value::Null),
            };
            o(what, session, &context, &detail);
        }
    }

    /// 誤りの行を書き、起きたこと（誤り）として知らせる（フックと通知に、起動・送信の失敗も届くように）
    fn error(&self, session: &str, message: String, context: Option<&Value>) {
        let detail = json!({ "message": message });
        self.write(session, "error", detail.clone());
        self.observe_in(Happening::Error, session, context, detail);
    }

    fn items(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Conversation>> {
        self.items.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 人に聞く要求の番号。同じ会話の記録にある番号とは重ならない
    /// （番号はプロセスの中の連番なので、起動し直すと 1 に戻る。画面はこの番号で要求を見分けるため）。
    fn permission_id(&self, session: &str) -> u64 {
        let last = {
            let log = self.log.lock().unwrap_or_else(|e| e.into_inner());
            let rows = log.read(session, Some("permission"), 1).unwrap_or_default();
            rows.last().and_then(|r| r.entry.get("id")).and_then(Value::as_u64).unwrap_or(0)
        };
        self.next.fetch_max(last + 1, Ordering::SeqCst);
        self.next.fetch_add(1, Ordering::SeqCst)
    }

    /// 今のエージェントのセッション（最後の acp の行から後）で、同じ知らせをもう記録に書いたか
    fn noticed(&self, session: &str, message: &str) -> bool {
        let log = self.log.lock().unwrap_or_else(|e| e.into_inner());
        let since = log.read(session, Some("acp"), 1).ok().and_then(|r| r.last().map(|r| r.seq)).unwrap_or(0);
        log.read(session, Some("notice"), i64::MAX as usize)
            .unwrap_or_default()
            .iter()
            .any(|r| r.seq > since && r.entry.get("message").and_then(Value::as_str) == Some(message))
    }

    fn write(&self, session: &str, kind: &str, entry: Value) {
        // 受け口に配り終えるまで記録のロックを持つ（別のスレッドの書き込みと、受け口に届く順が seq と入れ替わらないように）
        let mut log = self.log.lock().unwrap_or_else(|e| e.into_inner());
        let seq = match log.append(session, &[(kind.to_string(), entry.clone())]) {
            Ok(seq) => seq,
            Err(e) => {
                eprintln!("asterism: 会話の記録を書けません（{session}）: {e}");
                return;
            }
        };
        self.notify(&ConvMessage::Row { session, seq, kind, entry: &entry });
        drop(log);
    }

    fn listeners(&self) -> std::sync::MutexGuard<'_, Vec<(u64, ConvListener)>> {
        self.listeners.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn notify(&self, m: &ConvMessage) {
        self.listeners().retain(|(_, l)| l(m));
    }

    fn notify_status(&self, session: &str) {
        let state = self.items().get(session).map(|c| (c.running, c.exited));
        if let Some((running, exited)) = state {
            self.notify(&ConvMessage::Status { session, running, exited });
        }
    }

    /// 受け口を付ける。まだ行になっていない発言と思考のたまりを、この受け口に最初に渡してから登録する
    /// （新しい塊が、たまりより先に届かないように）。戻り値の番号で外す。
    pub fn attach(&self, listener: ConvListener) -> u64 {
        let mut listeners = self.listeners();
        for (session, c) in self.items().iter() {
            if !c.text.is_empty() {
                listener(&ConvMessage::Chunk { session, kind: c.text_kind, text: &c.text });
            }
            listener(&ConvMessage::Status { session, running: c.running, exited: c.exited });
        }
        let n = self.next.fetch_add(1, Ordering::SeqCst);
        listeners.push((n, listener));
        n
    }

    pub fn detach(&self, listener: u64) {
        self.listeners().retain(|(n, _)| *n != listener);
    }

    /// エージェントの発言（か思考）のたまり分を 1 行にして書く。
    fn flush_text(&self, session: &str) {
        let (kind, text) = self
            .items()
            .get_mut(session)
            .map(|c| (c.text_kind, std::mem::take(&mut c.text)))
            .unwrap_or(("agent", String::new()));
        if !text.is_empty() {
            self.write(session, kind, json!({ "text": text }));
        }
    }

    /// 発言か思考の塊をためる（種類が変わったら、前の種類のたまりを先に書く）。戻している途中は捨てる。
    /// たまりに足すのと受け口に配るのは、受け口の一覧のロックの中で行う（付けたときのたまりと順が入れ替わらないように）。
    fn buffer(&self, session: &str, kind: &'static str, text: &str) {
        let switch =
            self.items().get(session).is_some_and(|c| !c.replaying && c.text_kind != kind && !c.text.is_empty());
        if switch {
            self.flush_text(session);
        }
        let mut listeners = self.listeners();
        let added = self.items().get_mut(session).filter(|c| !c.replaying).map(|c| {
            c.text_kind = kind;
            c.text.push_str(text);
        });
        if added.is_some() {
            listeners.retain(|(_, l)| l(&ConvMessage::Chunk { session, kind, text }));
        }
    }

    /// 会話を始める。動いていれば何もしない（false）。前に記録したエージェントのセッションがあれば、それを戻す（`session/load`）。
    /// 動いていても作業フォルダが違えば（CLI の worktree.attach で関連付け直した）、止めて新しい場所で戻し直す（ターンの途中なら断る）。
    pub fn start(&self, session: &str, spec: &AgentSpec, context: Value) -> Result<bool, String> {
        let moved = match self.items().get(session) {
            Some(c) if !c.exited && c.cwd == spec.cwd => return Ok(false),
            Some(c) if !c.exited && c.running => {
                return Err(
                    "タスクの作業場所が変わりました。応答が終わってから（または止めてから）送り直してください".into()
                );
            }
            Some(c) => !c.exited,
            None => false,
        };
        if moved {
            self.stop(session)?;
        }
        let load = {
            let log = self.log.lock().unwrap_or_else(|e| e.into_inner());
            let rows = log.read(session, Some("acp"), 1).map_err(|e| e.to_string())?;
            rows.last().and_then(|r| r.entry.get("agentSession")).and_then(Value::as_str).map(String::from)
        };
        let (me, key) = (self.me.clone(), session.to_string());
        let generation = self.generations.fetch_add(1, Ordering::SeqCst);
        let sink = Arc::new(move |ev: AgentEvent| {
            let Some(me) = me.upgrade() else { return };
            // 起動し直した後の会話・止めた会話には当てない（まだ一覧に入れる前の最初のイベントは、今までどおり通す）
            let stale = me.items().get(&key).is_some_and(|c| c.generation != generation)
                || me.stopped.lock().unwrap_or_else(|e| e.into_inner()).get(&key).is_some_and(|g| *g >= generation);
            if !stale {
                me.on_event(&key, generation, ev);
            }
        });
        let handle = match self.runtime.start(spec, load.as_deref(), sink) {
            Ok(h) => h,
            Err(e) => {
                self.error(session, format!("エージェントを起動できませんでした: {e}"), Some(&context));
                return Err(e);
            }
        };
        self.items().insert(
            session.into(),
            Conversation {
                handle,
                context,
                cwd: spec.cwd.clone(),
                replaying: load.is_some(),
                agent_session: load,
                running: false,
                exited: false,
                text: String::new(),
                text_kind: "agent",
                generation,
            },
        );
        Ok(true)
    }

    /// 発言を送る（ターンの終わりは待たない）。
    /// 発言を送る（ターンの終わりは待たない）。発言の行は送る前に書く（速い返事が先に記録されないように）。ターンの途中は断る。
    pub fn send(&self, session: &str, text: &str) -> Result<(), String> {
        {
            let items = self.items();
            let c = items.get(session).filter(|c| !c.exited).ok_or_else(|| not_running(session))?;
            if c.running {
                return Err(format!("会話 {session} は応答の途中です。応答が終わるか停止してから送信してください"));
            }
        }
        self.flush_text(session);
        self.write(session, "user", json!({ "text": text }));
        let mut items = self.items();
        let c = items.get_mut(session).ok_or_else(|| not_running(session))?;
        match c.handle.prompt(text) {
            Ok(()) => {
                c.running = true;
                drop(items);
                self.notify_status(session);
                Ok(())
            }
            Err(e) => {
                drop(items);
                self.error(session, format!("送信できませんでした: {e}"), None);
                Err(e)
            }
        }
    }

    pub fn cancel(&self, session: &str) -> Result<(), String> {
        self.items().get(session).ok_or_else(|| not_running(session))?.handle.cancel();
        // ACP: 止めたら、答えを待っている権限には「取り消し」を返す（返さないとエージェントが待ち続ける）。画面の承認待ちも消す
        self.drop_pending(session, Some(("user", "停止したため取り消し")));
        Ok(())
    }

    pub fn stop(&self, session: &str) -> Result<(), String> {
        // まだ行にしていない発言を、会話を外す前に書く（外した後のイベントは捨てるので）
        self.flush_text(session);
        let mut c = self.items().remove(session).ok_or_else(|| not_running(session))?;
        self.stopped.lock().unwrap_or_else(|e| e.into_inner()).insert(session.into(), c.generation);
        c.handle.stop();
        // 答えを待っていた権限は取り消し、resolve の行も書く（画面の承認待ちを消す）
        self.drop_pending(session, Some(("user", "停止したため取り消し")));
        // ターンの途中なら、ここで終わりにする（外した会話のターンの終わりは捨てるので、画面が「実行中」のまま残る）
        if c.running {
            self.write(session, "turn", json!({ "stopReason": "cancelled" }));
            self.notify(&ConvMessage::Status { session, running: false, exited: true });
        }
        Ok(())
    }

    /// 答えを待っている権限に「取り消し」を返す。`row`（答えた人, 理由）があれば `resolve` の行も書く（画面の承認待ちを消す）
    fn drop_pending(&self, session: &str, row: Option<(&str, &str)>) {
        let ids: Vec<u64> = self.pending().iter().filter(|(_, p)| p.session == session).map(|(id, _)| *id).collect();
        for id in ids {
            let Some(p) = self.pending().remove(&id) else { continue };
            (p.reply)(None);
            if let Some((by, reason)) = row {
                let row = json!({ "id": id, "request": p.ask, "allow": false, "reason": reason, "by": by });
                self.write(session, "resolve", row);
            }
        }
    }

    pub fn stop_all(&self) {
        let sessions: Vec<String> = self.items().keys().cloned().collect();
        sessions.iter().for_each(|s| drop(self.stop(s)));
    }

    fn pending(&self) -> std::sync::MutexGuard<'_, BTreeMap<u64, Pending>> {
        self.pending.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn pending_list(&self) -> Vec<PendingInfo> {
        self.pending()
            .iter()
            .map(|(id, p)| PendingInfo { id: *id, session: p.session.clone(), ask: p.ask.clone() })
            .collect()
    }

    /// 人が答える。
    pub fn answer(&self, id: u64, allow: bool) -> Result<(), String> {
        let p = self.pending().remove(&id).ok_or_else(|| format!("承認待ち {id} が見つかりません"))?;
        let verdict = if allow {
            Verdict::Allow("利用者が許可".into())
        } else {
            Verdict::Deny("利用者が拒否".into())
        };
        self.resolve(&p.session, Some(id), &p.ask, p.reply, &verdict, "user");
        Ok(())
    }

    pub fn status(&self) -> Vec<ConversationInfo> {
        let listeners = self.listeners().len();
        self.items()
            .iter()
            .map(|(s, c)| ConversationInfo {
                session: s.clone(),
                agent_session: c.agent_session.clone(),
                running: c.running,
                exited: c.exited,
                listeners,
            })
            .collect()
    }

    /// 答えを返し、`resolve` の行を書く。`id` は人に聞いた要求の番号（`permission` の行と結び付ける）。ルールで決めたものは None
    fn resolve(&self, session: &str, id: Option<u64>, ask: &PermissionAsk, reply: Reply, verdict: &Verdict, by: &str) {
        let (allow, reason) = match verdict {
            Verdict::Allow(r) => (true, r.clone()),
            Verdict::Deny(r) => (false, r.clone()),
            Verdict::Ask => return,
        };
        reply(choose(&ask.options, allow));
        self.write(session, "resolve", json!({ "id": id, "request": ask, "allow": allow, "reason": reason, "by": by }));
    }

    /// `generation` は、そのイベントを送ったプロセスの起動の番号。会話の状態を変えるときは、ロックの中で今の番号と照らす
    /// （照らしてから変えるまでの間に起動し直されても、前のプロセスのイベントで新しい会話を変えない）
    fn on_event(&self, session: &str, generation: u64, ev: AgentEvent) {
        match ev {
            AgentEvent::Ready { agent_session, loaded } => {
                let changed = self.items().get_mut(session).filter(|c| c.generation == generation).is_some_and(|c| {
                    let changed = c.agent_session.as_deref() != Some(agent_session.as_str());
                    c.agent_session = Some(agent_session.clone());
                    c.replaying = false;
                    changed
                });
                if changed || !loaded {
                    self.write(session, "acp", json!({ "agentSession": agent_session, "loaded": loaded }));
                }
            }
            AgentEvent::Text(t) => self.buffer(session, "agent", &t),
            AgentEvent::Thought(t) => self.buffer(session, "thought", &t),
            AgentEvent::Tool { id, kind, title, status } => {
                if self.items().get(session).is_some_and(|c| c.replaying) {
                    return;
                }
                self.flush_text(session);
                self.write(session, "tool", json!({ "id": id, "kind": kind, "title": title, "status": status }));
            }
            AgentEvent::Permission { ask, reply } => {
                self.flush_text(session);
                let context = self.items().get(session).map(|c| c.context.clone()).unwrap_or(Value::Null);
                let verdict = (self.decider.lock().unwrap_or_else(|e| e.into_inner()).clone())(&context, &ask);
                if verdict == Verdict::Ask {
                    let id = self.permission_id(session);
                    let detail = json!({ "id": id, "request": ask });
                    self.write(session, "permission", detail.clone());
                    self.pending().insert(id, Pending { session: session.into(), ask, reply });
                    self.observe(Happening::ApprovalRequested, session, detail);
                } else {
                    self.resolve(session, None, &ask, reply, &verdict, "auto");
                }
            }
            AgentEvent::TurnEnd { stop_reason } => {
                self.flush_text(session);
                if let Some(c) = self.items().get_mut(session).filter(|c| c.generation == generation) {
                    c.running = false;
                }
                self.write(session, "turn", json!({ "stopReason": stop_reason }));
                self.notify_status(session);
                self.observe(Happening::TurnFinished, session, json!({ "stopReason": stop_reason }));
            }
            AgentEvent::Failed(message) => {
                self.flush_text(session);
                // ターンがエラーで返った（session/prompt の失敗）。ターンの途中のままにすると、次の送信を断り続ける
                if let Some(c) = self.items().get_mut(session).filter(|c| c.generation == generation) {
                    c.running = false;
                }
                self.error(session, message, None);
                self.notify_status(session);
            }
            AgentEvent::Notice(message) => {
                self.flush_text(session);
                // 戻したセッションでは、エージェントは同じ知らせを開き直すたびに送るので、そのセッションに書いたもの
                // （最後の acp の行より後）と同じなら書かない
                if self.noticed(session, &message) {
                    return;
                }
                // error の行にすると、画面がタスクを「エラー」にする（ターンは続いている）
                self.write(session, "notice", json!({ "message": message }));
            }
            AgentEvent::Exit => {
                self.flush_text(session);
                let current = self.items().get_mut(session).filter(|c| c.generation == generation).map(|c| {
                    c.exited = true;
                    c.running = false;
                });
                // 落ちたエージェントへの承認待ちは、答えても届かないので消す
                if current.is_some() {
                    self.drop_pending(session, Some(("auto", "エージェントが終了したため取り消し")));
                }
                self.notify_status(session);
            }
        }
    }
}

/// 許可なら allow_once（無ければ allow_always）、拒否なら reject_once（無ければ reject_always）の選択肢。無ければ取り消し。
fn choose(options: &[PermissionChoice], allow: bool) -> Option<String> {
    let order: &[&str] = if allow { &["allow_once", "allow_always"] } else { &["reject_once", "reject_always"] };
    order.iter().find_map(|k| options.iter().find(|o| o.kind == *k).map(|o| o.id.clone()))
}

fn not_running(session: &str) -> String {
    format!("会話 {session} は開始されていません")
}
