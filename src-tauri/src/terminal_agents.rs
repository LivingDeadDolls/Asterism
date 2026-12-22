//! ターミナルで動くエージェントの TUI の状態が変わったら（組み立てだけ）:
//! - 全ウィンドウに `terminal-agent` として配る（カードの状態）。サブエージェントの一覧が変わったら `terminal-subagents`
//! - 会話と同じ「起きたこと」として、利用者のフック・通知に流す（承認待ちになった・ターンが終わった）

use std::sync::Arc;

use asterism_session::conversations::{Happening, Observer};
use asterism_terminal::{
    agent::{AgentChange, AgentState},
    terminals::Terminals,
};
use serde_json::json;
use tauri::{AppHandle, Emitter};

pub fn start(app: AppHandle, terminals: &Terminals, happened: Observer) {
    // サブエージェントの一覧が変わった。画面は terminal.list で取り直す
    let emitter = app.clone();
    terminals.observe_subagents(Arc::new(move |terminal: &str, task: &str| {
        let _ = emitter.emit("terminal-subagents", json!({ "terminal": terminal, "task": task }));
    }));
    terminals.observe(Arc::new(move |c: &AgentChange| {
        let _ = app.emit("terminal-agent", c);
        if let Some((what, detail)) = happening(c) {
            // 通知とフックは時間がかかることがあるので、出力を読むスレッドを待たせない
            let (happened, task, context) = (happened.clone(), c.task.clone(), c.context.clone());
            std::thread::spawn(move || happened(what, &task, &context, &detail));
        }
    }));
}

/// 会話の「起きたこと」に当たるものと、その中身。承認待ちになったとき・作業中か待ちから入力待ちになったとき（ターンの終わり）。
fn happening(c: &AgentChange) -> Option<(Happening, serde_json::Value)> {
    match (&c.before, &c.state) {
        (before, Some(AgentState::Waiting { message })) if !matches!(before, Some(AgentState::Waiting { .. })) => {
            let title = message.clone().unwrap_or_else(|| "承認待ち".into());
            Some((Happening::ApprovalRequested, json!({ "request": { "title": title }, "terminal": c.terminal })))
        }
        (Some(AgentState::Working | AgentState::Waiting { .. }), Some(AgentState::Idle)) => {
            Some((Happening::TurnFinished, json!({ "terminal": c.terminal })))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(before: Option<AgentState>, state: Option<AgentState>) -> AgentChange {
        AgentChange {
            terminal: "t1".into(),
            task: "web/a".into(),
            panel: "p".into(),
            state,
            before,
            context: json!({}),
        }
    }

    #[test]
    fn waiting_and_turn_end_become_happenings() {
        let waiting = Some(AgentState::Waiting { message: Some("Edit README.md".into()) });
        let (what, detail) = happening(&change(Some(AgentState::Working), waiting.clone())).unwrap();
        assert_eq!((what, &detail["request"]["title"]), (Happening::ApprovalRequested, &json!("Edit README.md")));
        assert!(happening(&change(waiting.clone(), waiting.clone())).is_none(), "待ちのままなら 2 度は知らせない");
        assert_eq!(happening(&change(waiting, Some(AgentState::Idle))).unwrap().0, Happening::TurnFinished);
        assert!(happening(&change(None, Some(AgentState::Idle))).is_none(), "始めの入力待ちはターンの終わりではない");
        assert!(happening(&change(Some(AgentState::Idle), None)).is_none());
    }
}
