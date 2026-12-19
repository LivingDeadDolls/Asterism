//! テストと手での確認に使う、stdio で ACP v1 を話す偽のエージェント（.app には入れない。入るのは本体と CLI だけ）。
//! - 発言を受け取ると、`受け取りました: <発言>` を 2 つの塊に分けて流し、ターンを終える
//! - 発言に `permission` を含むと、コマンド（`permission:<コマンド>` で指定。省略すると `rm -rf build`）を実行してよいか権限を求め、
//!   答え（allow / reject / cancelled）を流してから終える
//! - 発言に `slow` を含むと、終える前に 3 秒待つ（cancel の確認用。cancel が来たら `cancelled` で終える）
//! - `session/load` を受け付ける（`loadSession` の能力を出す）。読み込んだら `続きから: <ID>` を流す
//! - 設定の選択肢（モデル `fake-small`・`fake-large`、推論の強さはモデルごとに `low`・`high` と `high`・`max`）を出し、
//!   `session/set_config_option` を受け付ける（選択肢に無い値は断る）。返事には今のすべての設定を入れる（ACP のとおり。
//!   モデルを変えると推論の強さの選択肢が変わる）。発言が `config` なら今の値を答える

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

use agent_client_protocol::v1::schema::{
    AgentCapabilities, CancelNotification, ContentBlock, ContentChunk, InitializeRequest, InitializeResponse,
    LoadSessionRequest, LoadSessionResponse, NewSessionRequest, NewSessionResponse, PermissionOption,
    PermissionOptionKind, PromptRequest, PromptResponse, RequestPermissionOutcome, RequestPermissionRequest,
    SessionConfigOption, SessionConfigOptionCategory, SessionConfigSelectOption, SessionNotification, SessionUpdate,
    SetSessionConfigOptionRequest, SetSessionConfigOptionResponse, StopReason, TextContent, ToolCall, ToolCallStatus,
    ToolCallUpdate, ToolCallUpdateFields, ToolKind,
};
use agent_client_protocol::{Agent, Stdio};

/// セッションを作ったときに受け取った MCP サーバーの名前（`mcp` と送ると答える）
static MCP: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn remember_mcp(servers: &[agent_client_protocol::v1::schema::McpServer]) {
    let name = |s: &agent_client_protocol::v1::schema::McpServer| {
        serde_json::to_value(s).ok()?.get("name")?.as_str().map(String::from)
    };
    *MCP.lock().unwrap() = servers.iter().filter_map(name).collect();
}

/// 今のモデルと推論の強さ
static CONFIG: std::sync::Mutex<(String, String)> = std::sync::Mutex::new((String::new(), String::new()));

fn config_options() -> Vec<SessionConfigOption> {
    let mut c = CONFIG.lock().unwrap();
    if c.0.is_empty() {
        *c = ("fake-small".into(), "low".into());
    }
    fn select(id: &str, category: SessionConfigOptionCategory, current: &str, values: &[&str]) -> SessionConfigOption {
        let options: Vec<_> =
            values.iter().map(|v| SessionConfigSelectOption::new(v.to_string(), v.to_string())).collect();
        SessionConfigOption::select(id.to_string(), id.to_string(), current.to_string(), options).category(category)
    }
    vec![
        select("model", SessionConfigOptionCategory::Model, &c.0, MODELS),
        select("effort", SessionConfigOptionCategory::ThoughtLevel, &c.1, efforts(&c.0)),
    ]
}

const MODELS: &[&str] = &["fake-small", "fake-large"];

/// モデルごとの推論の強さ（実物の Claude のアダプタも、選択肢をそのときのモデルから作る）
fn efforts(model: &str) -> &'static [&'static str] {
    if model == "fake-large" { &["high", "max"] } else { &["low", "high"] }
}

/// ツール呼び出しの通し番号
static CALLS: AtomicU64 = AtomicU64::new(1);

fn chunk(session: &agent_client_protocol::v1::schema::SessionId, text: &str) -> SessionNotification {
    SessionNotification::new(
        session.clone(),
        SessionUpdate::AgentMessageChunk(ContentChunk::new(ContentBlock::Text(TextContent::new(text)))),
    )
}

fn text_of(prompt: &PromptRequest) -> String {
    prompt
        .prompt
        .iter()
        .filter_map(|b| if let ContentBlock::Text(t) = b { Some(t.text.clone()) } else { None })
        .collect::<Vec<_>>()
        .join("")
}

fn main() -> agent_client_protocol::Result<()> {
    let sessions = Arc::new(AtomicU64::new(1));
    let cancelled = Arc::new(AtomicBool::new(false));
    let on_cancel = cancelled.clone();
    futures::executor::block_on(
        Agent
            .v1()
            .name("asterism-fake-agent")
            .on_receive_request(
                async move |init: InitializeRequest, responder, _cx| {
                    responder.respond(
                        InitializeResponse::new(init.protocol_version)
                            .agent_capabilities(AgentCapabilities::new().load_session(true)),
                    )
                },
                agent_client_protocol::on_receive_request!(),
            )
            .on_receive_request(
                async move |new: NewSessionRequest, responder, _cx| {
                    remember_mcp(&new.mcp_servers);
                    let n = sessions.fetch_add(1, Ordering::SeqCst);
                    responder
                        .respond(NewSessionResponse::new(format!("fake-session-{n}")).config_options(config_options()))
                },
                agent_client_protocol::on_receive_request!(),
            )
            .on_receive_request(
                async move |load: LoadSessionRequest, responder, cx| {
                    remember_mcp(&load.mcp_servers);
                    cx.send_notification(chunk(&load.session_id, &format!("続きから: {}", load.session_id)))?;
                    responder.respond(LoadSessionResponse::new().config_options(config_options()))
                },
                agent_client_protocol::on_receive_request!(),
            )
            .on_receive_request(
                async move |set: SetSessionConfigOptionRequest, responder, _cx| {
                    let value = serde_json::to_value(&set.value).ok();
                    let value = value.as_ref().and_then(|v| v["value"].as_str()).unwrap_or_default().to_string();
                    {
                        let mut c = CONFIG.lock().unwrap();
                        let is_model = &*set.config_id.0 == "model";
                        if !(if is_model { MODELS } else { efforts(&c.0) }).contains(&value.as_str()) {
                            drop(c);
                            return responder.respond_with_error(agent_client_protocol::Error::invalid_params());
                        }
                        if is_model {
                            // 新しいモデルに無い推論の強さは、そのモデルの最初の値に戻す
                            if !efforts(&value).contains(&c.1.as_str()) {
                                c.1 = efforts(&value)[0].into();
                            }
                            c.0 = value;
                        } else {
                            c.1 = value
                        }
                    }
                    responder.respond(SetSessionConfigOptionResponse::new(config_options()))
                },
                agent_client_protocol::on_receive_request!(),
            )
            .on_receive_notification(
                async move |_c: CancelNotification, _cx| {
                    on_cancel.store(true, Ordering::SeqCst);
                    Ok(())
                },
                agent_client_protocol::on_receive_notification!(),
            )
            .on_receive_request(
                async move |prompt: PromptRequest, responder, cx| {
                    // 権限の返事を待つので、受け手の外（spawn した中）で進める（受け手の中で待つと固まる）
                    let cancelled = cancelled.clone();
                    cancelled.store(false, Ordering::SeqCst);
                    let task_cx = cx.clone();
                    cx.spawn(async move {
                        let cx = task_cx;
                        let session = prompt.session_id.clone();
                        let text = text_of(&prompt);
                        cx.send_notification(SessionNotification::new(
                            session.clone(),
                            SessionUpdate::AgentThoughtChunk(ContentChunk::new(ContentBlock::Text(TextContent::new(
                                "考え中",
                            )))),
                        ))?;
                        cx.send_notification(chunk(&session, "受け取りました: "))?;
                        cx.send_notification(chunk(&session, &text))?;
                        if text.trim() == "config" {
                            let (model, effort) = CONFIG.lock().unwrap().clone();
                            cx.send_notification(chunk(&session, &format!(" / model={model} effort={effort}")))?;
                        }
                        if text.trim() == "mcp" {
                            let names = MCP.lock().unwrap().join(",");
                            cx.send_notification(chunk(&session, &format!(" / MCP: {names}")))?;
                        }
                        if text.contains("permission") {
                            let command = text
                                .split_once("permission:")
                                .map(|(_, c)| c.trim())
                                .filter(|c| !c.is_empty())
                                .unwrap_or("rm -rf build");
                            // ACP では toolCallId はセッションの中で一意（起動し直した後の記録とも重ならないよう、プロセス番号も入れる）
                            let id = format!("call-{}-{}", std::process::id(), CALLS.fetch_add(1, Ordering::SeqCst));
                            let call = ToolCallUpdate::new(
                                id.clone(),
                                ToolCallUpdateFields::new()
                                    .title(format!("{command} を実行"))
                                    .kind(ToolKind::Execute)
                                    .raw_input(serde_json::json!({ "command": command })),
                            );
                            let options = vec![
                                PermissionOption::new("allow", "許可", PermissionOptionKind::AllowOnce),
                                PermissionOption::new("reject", "拒否", PermissionOptionKind::RejectOnce),
                            ];
                            cx.send_notification(SessionNotification::new(
                                session.clone(),
                                SessionUpdate::ToolCall(
                                    ToolCall::new(id.clone(), format!("{command} を実行"))
                                        .kind(ToolKind::Execute)
                                        .status(ToolCallStatus::Pending),
                                ),
                            ))?;
                            let answer = cx
                                .send_request(RequestPermissionRequest::new(session.clone(), call, options))
                                .block_task()
                                .await?;
                            let said = match answer.outcome {
                                RequestPermissionOutcome::Selected(s) => s.option_id.to_string(),
                                _ => "cancelled".to_string(),
                            };
                            let status =
                                if said == "allow" { ToolCallStatus::Completed } else { ToolCallStatus::Failed };
                            cx.send_notification(SessionNotification::new(
                                session.clone(),
                                SessionUpdate::ToolCallUpdate(ToolCallUpdate::new(
                                    id,
                                    ToolCallUpdateFields::new().status(status),
                                )),
                            ))?;
                            cx.send_notification(chunk(&session, &format!(" / 権限の答え: {said}")))?;
                        }
                        if text.contains("slow") {
                            // 待つのは別のスレッドで（この中で寝ると、1 本の実行器が止まり cancel の通知を受け取れない）
                            let (done, wait) = futures::channel::oneshot::channel();
                            let flag = cancelled.clone();
                            std::thread::spawn(move || {
                                for _ in 0..30 {
                                    if flag.load(Ordering::SeqCst) {
                                        let _ = done.send(true);
                                        return;
                                    }
                                    std::thread::sleep(Duration::from_millis(100));
                                }
                                let _ = done.send(false);
                            });
                            if wait.await.unwrap_or(false) {
                                return responder.respond(PromptResponse::new(StopReason::Cancelled));
                            }
                        }
                        // 権限を待つ間に cancel が来たときも、ACP のとおり cancelled で終える
                        let reason =
                            if cancelled.load(Ordering::SeqCst) { StopReason::Cancelled } else { StopReason::EndTurn };
                        responder.respond(PromptResponse::new(reason))
                    })
                },
                agent_client_protocol::on_receive_request!(),
            )
            .connect_to(Stdio::new()),
    )
}
