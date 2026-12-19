//! `agent.launch`（CLI から、タスクのターミナルでエージェントの TUI を起動する）を core に登録する（組み立てだけ）。
//! コマンド行（フック・権限のモード・最初の指示）は画面が作る（`agentCommandLine`。タスク作成と同じもの）ので、
//! ここは画面に頼み（Tauri のイベント `agent-launch`）、そのタスクとパネルのターミナルが動き出すまで待って ID を返す。
//! 権限のモードは呼ぶ側から受けない（そのタスクの設定 approval.mode で決まる）。

use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use asterism_core::core::Core;
use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

pub const LAUNCH_EVENT: &str = "agent-launch";
/// 画面が起動するまで待つ上限
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LaunchArgs {
    /// タスクの ID（CLI では環境変数 ASTERISM_TASK のもの）
    task: String,
    /// エージェント（agents.profiles のキー。例: claude・codex）
    agent: String,
    /// 最初の指示（省略すると起動だけ）
    #[serde(default)]
    prompt: String,
}

pub fn register(core: &Arc<Core>, app: AppHandle) {
    let spec = CommandSpec {
        id: "agent.launch".into(),
        title: "エージェントを起動".into(),
        args: json!({
            "type": "object",
            "description": "タスクのターミナルの新しいタブで、エージェントの TUI を起動します。返る terminal と turn を agent.wait に渡します。",
            "additionalProperties": false,
            "required": ["task", "agent"],
            "properties": {
                "task": { "type": "string", "description": "タスクの ID（エージェントの中からは環境変数 ASTERISM_TASK）" },
                "agent": { "type": "string", "description": "agents.profiles のキー（claude・codex など）" },
                "prompt": { "type": "string", "description": "最初の指示（省略すると起動のみ）" }
            }
        }),
        when: None,
        hidden: true,
    };
    let terminals = core.terminals();
    let seq = Arc::new(AtomicU64::new(0));
    let handler = Arc::new(move |args: Value| {
        let a: LaunchArgs =
            serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))?;
        if a.agent.is_empty() || !a.agent.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
            return Err(CommandError::new(
                ErrorCode::InvalidArgs,
                format!("エージェントの名前が不正です: {}", a.agent),
            ));
        }
        // 画面が作るタブの名前（terminal-N）と重ならず、起動し直しても重ならない ID
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let panel = format!("agent-{now}-{}", seq.fetch_add(1, Ordering::SeqCst));
        let request = json!({ "task": a.task, "panel": panel, "agent": a.agent, "prompt": a.prompt });
        app.emit(LAUNCH_EVENT, &request).map_err(|e| CommandError::new(ErrorCode::Failed, e.to_string()))?;
        let began = Instant::now();
        while began.elapsed() < LAUNCH_TIMEOUT {
            let live = terminals.list().into_iter().find(|t| t.task == a.task && t.panel == panel && !t.exited);
            if let Some(t) = live {
                return Ok(json!({ "terminal": t.id, "panel": panel, "turn": 0 }));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Err(CommandError::new(
            ErrorCode::Failed,
            format!(
                "エージェントを起動できませんでした（タスク {} が見つからないか、アプリの画面が開いていません）",
                a.task
            ),
        ))
    });
    if let Err(e) = core.register(spec, handler) {
        eprintln!("asterism: agent.launch を登録できません: {e:?}");
    }
}
