//! ACP（Agent Client Protocol v1）の adapter。公式の Rust SDK（agent-client-protocol）で、asterism-session の port（`AgentRuntime`）を実装する。
//! - エージェントは作業フォルダ（タスクのワークツリー）で、自分のプロセスグループで起こす（止めるときはグループごと）
//! - SDK は非同期なので、この adapter の中のスレッドで動かす（責務の crate にランタイムを持ち込まない）
//! - `fs/*` と `terminal/*` の能力は宣言しない（DESIGN §2。ファイル操作とコマンドの実行はエージェント自身に任せる）

use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

use agent_client_protocol::{
    Agent, ByteStreams, Client,
    schema::ProtocolVersion,
    v1::{
        ConnectionTo,
        schema::{
            CancelNotification, ContentBlock, InitializeRequest, LoadSessionRequest, NewSessionRequest, PromptRequest,
            RequestPermissionOutcome, RequestPermissionRequest, RequestPermissionResponse, SelectedPermissionOutcome,
            SessionNotification, SessionUpdate, TextContent,
        },
    },
};
use asterism_session::agent::{
    AgentEvent, AgentHandle, AgentRuntime, AgentSink, AgentSpec, PermissionAsk, PermissionChoice,
};
use futures::{StreamExt, channel::mpsc};

/// 本物のエージェントの起動。
#[derive(Default)]
pub struct AcpRuntime;

enum Cmd {
    Prompt(String),
    Cancel,
    Stop,
}

struct Handle {
    tx: mpsc::UnboundedSender<Cmd>,
    pid: u32,
}

impl AgentHandle for Handle {
    fn prompt(&self, text: &str) -> Result<(), String> {
        self.tx.unbounded_send(Cmd::Prompt(text.into())).map_err(|_| "エージェントはもう止まっています".to_string())
    }
    fn cancel(&self) {
        let _ = self.tx.unbounded_send(Cmd::Cancel);
    }
    fn stop(&mut self) {
        let _ = self.tx.unbounded_send(Cmd::Stop);
        // `npx …` のように子をさらに起こすエージェントもあるので、グループごと止める
        // SAFETY: killpg はシグナルを送るだけで、メモリには触らない
        unsafe {
            libc::killpg(self.pid as libc::pid_t, libc::SIGTERM);
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// 列挙の値を ACP の書き方（snake_case の文字列）にする。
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
        let mut child = Command::new(&spec.program)
            .args(&spec.args)
            .current_dir(&spec.cwd)
            .envs(spec.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map_err(|e| format!("{} を起動できません: {e}", spec.program))?;
        let pid = child.id();
        let stdin = blocking::Unblock::new(child.stdin.take().ok_or("stdin を取れません")?);
        let stdout = blocking::Unblock::new(child.stdout.take().ok_or("stdout を取れません")?);
        let (tx, rx) = mpsc::unbounded();
        let (cwd, load) = (spec.cwd.clone(), load.map(String::from));
        std::thread::spawn(move || {
            let result = futures::executor::block_on(run(ByteStreams::new(stdin, stdout), cwd, load, rx, sink.clone()));
            if let Err(e) = result {
                sink(AgentEvent::Failed(e.to_string()));
            }
            let _ = child.wait();
            sink(AgentEvent::Exit);
        });
        Ok(Box::new(Handle { tx, pid }))
    }
}

async fn run(
    transport: ByteStreams<blocking::Unblock<std::process::ChildStdin>, blocking::Unblock<std::process::ChildStdout>>,
    cwd: std::path::PathBuf,
    load: Option<String>,
    mut rx: mpsc::UnboundedReceiver<Cmd>,
    sink: AgentSink,
) -> agent_client_protocol::Result<()> {
    let (on_update, on_permission) = (sink.clone(), sink.clone());
    Client
        .v1()
        .name("asterism")
        .on_receive_notification(
            async move |n: SessionNotification, _cx| {
                if let SessionUpdate::AgentMessageChunk(chunk) = n.update
                    && let ContentBlock::Text(t) = chunk.content
                {
                    on_update(AgentEvent::Text(t.text));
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
                && cx.send_request(LoadSessionRequest::new(id.clone(), cwd.clone())).block_task().await.is_ok()
            {
                session = Some((id, true));
            }
            let (id, loaded) = match session {
                Some(s) => s,
                None => (
                    cx.send_request(NewSessionRequest::new(cwd.clone())).block_task().await?.session_id.to_string(),
                    false,
                ),
            };
            sink(AgentEvent::Ready { agent_session: id.clone(), loaded });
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
