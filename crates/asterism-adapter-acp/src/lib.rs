//! ACP（Agent Client Protocol v1）の adapter。公式の Rust SDK（agent-client-protocol）で、asterism-session の port（`AgentRuntime`）を実装する。
//! - エージェントは作業フォルダ（タスクのワークツリー）で、自分のプロセスグループで起こす（止めるときはグループごと）
//! - SDK は非同期なので、この adapter の中のスレッドで動かす（責務の crate にランタイムを持ち込まない）
//! - `fs/*` と `terminal/*` の能力は宣言しない（DESIGN §2。ファイル操作とコマンドの実行はエージェント自身に任せる）

use std::{
    ffi::OsString,
    io::Read,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use agent_client_protocol::{
    Agent, ByteStreams, Client,
    schema::ProtocolVersion,
    v1::{
        ConnectionTo,
        schema::{
            CancelNotification, ContentBlock, EnvVariable, InitializeRequest, LoadSessionRequest, McpServer,
            McpServerStdio, NewSessionRequest, PromptRequest, RequestPermissionOutcome, RequestPermissionRequest,
            RequestPermissionResponse, SelectedPermissionOutcome, SessionNotification, SessionUpdate, TextContent,
        },
    },
};
use asterism_session::agent::{
    AgentEvent, AgentHandle, AgentRuntime, AgentSink, AgentSpec, PermissionAsk, PermissionChoice,
};
use futures::{StreamExt, channel::mpsc};

mod config;

/// 失敗の理由に添える stderr の末尾（バイト）。
const STDERR_TAIL: usize = 4096;

/// 本物のエージェントの起動。
#[derive(Default)]
pub struct AcpRuntime {
    /// エージェントを探し、エージェントに渡す PATH（起動のたびに呼ぶ）。None なら Asterism の PATH のまま
    path: Option<PathFn>,
}

type PathFn = Box<dyn Fn() -> Option<OsString> + Send + Sync>;

impl AcpRuntime {
    /// 探すフォルダを渡す（Finder から起動した .app の PATH には Homebrew の npx・node が無いため。組み立て側がターミナルと同じものを渡す）
    pub fn with_path(path: impl Fn() -> Option<OsString> + Send + Sync + 'static) -> Self {
        Self { path: Some(Box::new(path)) }
    }
}

enum Cmd {
    Prompt(String),
    Cancel,
    Stop,
}

struct Handle {
    tx: mpsc::UnboundedSender<Cmd>,
    pid: u32,
    /// 子を回収した（pid はもう別のプロセスに使い回されうるので、シグナルを送らない）
    reaped: Arc<AtomicBool>,
    stopped: bool,
}

impl AgentHandle for Handle {
    fn prompt(&self, text: &str) -> Result<(), String> {
        self.tx.unbounded_send(Cmd::Prompt(text.into())).map_err(|_| "エージェントはすでに停止しています".to_string())
    }
    fn cancel(&self) {
        let _ = self.tx.unbounded_send(Cmd::Cancel);
    }
    fn stop(&mut self) {
        if std::mem::replace(&mut self.stopped, true) {
            return;
        }
        let _ = self.tx.unbounded_send(Cmd::Stop);
        // `npx …` のように子をさらに起こすエージェントもあるので、グループごと止める（回収した後は送らない）
        if !self.reaped.load(Ordering::SeqCst) {
            // SAFETY: killpg はシグナルを送るだけで、メモリには触らない
            unsafe {
                libc::killpg(self.pid as libc::pid_t, libc::SIGTERM);
            }
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// 列挙の値を ACP の書き方（snake_case の文字列）にする。
/// 設定の MCP サーバーを、ACP の `mcpServers`（stdio）にする。
fn mcp_servers(spec: &AgentSpec) -> Vec<McpServer> {
    spec.mcp_servers
        .iter()
        .map(|s| {
            let env = s.env.iter().map(|(k, v)| EnvVariable::new(k, v)).collect();
            McpServer::Stdio(McpServerStdio::new(&s.name, &s.command).args(s.args.clone()).env(env))
        })
        .collect()
}

fn wire<T: serde::Serialize>(v: &T) -> Option<String> {
    serde_json::to_value(v).ok().and_then(|v| v.as_str().map(String::from))
}

fn to_ask(req: &RequestPermissionRequest) -> PermissionAsk {
    let f = &req.tool_call.fields;
    PermissionAsk {
        title: f.title.clone(),
        kind: f.kind.as_ref().and_then(wire),
        raw_input: f.raw_input.clone(),
        paths: f.locations.iter().flatten().map(|l| l.path.to_string_lossy().into_owned()).collect(),
        options: req
            .options
            .iter()
            .map(|o| PermissionChoice {
                id: o.option_id.to_string(),
                name: o.name.clone(),
                kind: wire(&o.kind).unwrap_or_default(),
            })
            .collect(),
    }
}

impl AgentRuntime for AcpRuntime {
    fn start(&self, spec: &AgentSpec, load: Option<&str>, sink: AgentSink) -> Result<Box<dyn AgentHandle>, String> {
        if !spec.cwd.is_dir() {
            return Err(format!("{} はフォルダではありません", spec.cwd.display()));
        }
        let mut cmd = Command::new(&spec.program);
        // 名前だけの program は子の PATH で探される。npx の中の node も、エージェントが起こす MCP サーバーも同じ PATH を使う
        // （プロファイルの env に PATH があれば、そちらが勝つ）
        if let Some(path) = self.path.as_ref().and_then(|f| f()) {
            cmd.env("PATH", path);
        }
        let mut child = cmd
            .args(&spec.args)
            .current_dir(&spec.cwd)
            .envs(spec.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|e| format!("{} を起動できません: {e}", spec.program))?;
        let pid = child.id();
        // 失敗の理由に添えるため、stderr の末尾を持つ（実物の最初の 1 回で、なぜ動かないかを見えるように）
        let stderr_tail = Arc::new(Mutex::new(Vec::<u8>::new()));
        if let Some(mut err) = child.stderr.take() {
            let tail = stderr_tail.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                while let Ok(n) = err.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    let mut t = tail.lock().unwrap_or_else(|e| e.into_inner());
                    t.extend_from_slice(&buf[..n]);
                    let over = t.len().saturating_sub(STDERR_TAIL);
                    t.drain(..over);
                }
            });
        }
        let reaped = Arc::new(AtomicBool::new(false));
        let stdin = blocking::Unblock::new(child.stdin.take().ok_or("stdin を取得できません")?);
        let stdout = blocking::Unblock::new(child.stdout.take().ok_or("stdout を取得できません")?);
        let (tx, rx) = mpsc::unbounded();
        let (cwd, load) = (spec.cwd.clone(), load.map(String::from));
        let mcp = mcp_servers(spec);
        let wants = (spec.model.clone(), spec.effort.clone());
        let done = reaped.clone();
        std::thread::spawn(move || {
            let result = futures::executor::block_on(run(
                ByteStreams::new(stdin, stdout),
                cwd,
                mcp,
                load,
                wants,
                rx,
                sink.clone(),
            ));
            // 失敗で抜けたら止める（stdin が閉じても終わらないエージェントだと、wait が戻らず失敗を知らせられない）
            if result.is_err() {
                // SAFETY: killpg はシグナルを送るだけで、メモリには触らない。回収の前なので pid は使い回されていない
                unsafe {
                    libc::killpg(pid as libc::pid_t, libc::SIGTERM);
                }
            }
            let _ = child.wait();
            done.store(true, Ordering::SeqCst);
            if let Err(e) = result {
                let tail =
                    String::from_utf8_lossy(&stderr_tail.lock().unwrap_or_else(|e| e.into_inner())).trim().to_string();
                let message = if tail.is_empty() {
                    e.to_string()
                } else {
                    format!("{e}\n--- エージェントの stderr の末尾 ---\n{tail}")
                };
                sink(AgentEvent::Failed(message));
            }
            sink(AgentEvent::Exit);
        });
        Ok(Box::new(Handle { tx, pid, reaped, stopped: false }))
    }
}

async fn run(
    transport: ByteStreams<blocking::Unblock<std::process::ChildStdin>, blocking::Unblock<std::process::ChildStdout>>,
    cwd: std::path::PathBuf,
    mcp: Vec<McpServer>,
    load: Option<String>,
    (model, effort): (Option<String>, Option<String>),
    mut rx: mpsc::UnboundedReceiver<Cmd>,
    sink: AgentSink,
) -> agent_client_protocol::Result<()> {
    let (on_update, on_permission) = (sink.clone(), sink.clone());
    Client
        .v1()
        .name("asterism")
        .on_receive_notification(
            async move |n: SessionNotification, _cx| {
                let text = |c: agent_client_protocol::v1::schema::ContentChunk| match c.content {
                    ContentBlock::Text(t) => Some(t.text),
                    _ => None,
                };
                match n.update {
                    SessionUpdate::AgentMessageChunk(c) => {
                        text(c).into_iter().for_each(|t| on_update(AgentEvent::Text(t)))
                    }
                    SessionUpdate::AgentThoughtChunk(c) => {
                        text(c).into_iter().for_each(|t| on_update(AgentEvent::Thought(t)))
                    }
                    SessionUpdate::ToolCall(t) => on_update(AgentEvent::Tool {
                        id: t.tool_call_id.to_string(),
                        kind: wire(&t.kind),
                        title: Some(t.title),
                        status: wire(&t.status),
                    }),
                    SessionUpdate::ToolCallUpdate(u) => on_update(AgentEvent::Tool {
                        id: u.tool_call_id.to_string(),
                        kind: u.fields.kind.as_ref().and_then(wire),
                        title: u.fields.title.clone(),
                        status: u.fields.status.as_ref().and_then(wire),
                    }),
                    // 計画・使えるコマンドなどは、まだ画面に出さない
                    _ => {}
                }
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |req: RequestPermissionRequest, responder, cx| {
                // 答えは人が出すこともあるので、受け手の中では待たない（待つと接続が止まる）。答えは oneshot で受け取って返す
                let (answer, answered) = futures::channel::oneshot::channel::<Option<String>>();
                on_permission(AgentEvent::Permission {
                    ask: to_ask(&req),
                    reply: Box::new(move |o| {
                        let _ = answer.send(o);
                    }),
                });
                cx.spawn(async move {
                    let outcome = match answered.await.ok().flatten() {
                        Some(id) => RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(id)),
                        None => RequestPermissionOutcome::Cancelled,
                    };
                    responder.respond(RequestPermissionResponse::new(outcome))
                })
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(transport, async move |cx: ConnectionTo<Agent>| {
            let init = cx.send_request(InitializeRequest::new(ProtocolVersion::V1)).block_task().await?;
            // 前のセッションがあり、エージェントが session/load できれば戻す。できなければ新しいセッション
            let mut session = None;
            if let Some(id) = load.filter(|_| init.agent_capabilities.load_session)
                && let Ok(r) = cx
                    .send_request(LoadSessionRequest::new(id.clone(), cwd.clone()).mcp_servers(mcp.clone()))
                    .block_task()
                    .await
            {
                session = Some((id, true, r.config_options));
            }
            let (id, loaded, options) = match session {
                Some(s) => s,
                None => {
                    let r = cx
                        .send_request(NewSessionRequest::new(cwd.clone()).mcp_servers(mcp.clone()))
                        .block_task()
                        .await?;
                    (r.session_id.to_string(), false, r.config_options)
                }
            };
            sink(AgentEvent::Ready { agent_session: id.clone(), loaded });
            // 最初の発言より先に当てる（届いた発言は rx にたまって待つ）。起動し直したときも当て直す
            let options = options.unwrap_or_default();
            config::apply(&cx, &id, &options, model.as_deref(), effort.as_deref(), loaded, &sink).await;
            while let Some(cmd) = rx.next().await {
                match cmd {
                    Cmd::Prompt(text) => {
                        // ターンの終わりは待たない（待つと cancel を受け付けられない）
                        let (cx2, sink2, id2) = (cx.clone(), sink.clone(), id.clone());
                        cx.spawn(async move {
                            let req = PromptRequest::new(id2, vec![ContentBlock::Text(TextContent::new(text))]);
                            match cx2.send_request(req).block_task().await {
                                Ok(r) => {
                                    sink2(AgentEvent::TurnEnd { stop_reason: wire(&r.stop_reason).unwrap_or_default() })
                                }
                                Err(e) => sink2(AgentEvent::Failed(e.to_string())),
                            }
                            Ok(())
                        })?;
                    }
                    Cmd::Cancel => cx.send_notification(CancelNotification::new(id.clone()))?,
                    Cmd::Stop => break,
                }
            }
            Ok(())
        })
        .await
}
