//! ターミナルで動いているエージェントの TUI の状態（作業中・承認待ち・入力待ち）。持ち主は `Terminals`（ターミナルごとに 1 つ）。
//! 状態を変えるのは、端末の合図（`signals`）と、エージェントのフックからの報告（`terminal.agentReport`）と、エージェントが終わったこと。

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::signals::Signal;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum AgentState {
    /// 作業中
    Working,
    /// 人の答えを待っている（承認など）
    Waiting {
        #[serde(skip_serializing_if = "Option::is_none")]
        message: Option<String>,
    },
    /// 入力待ち（ターンが終わった）
    Idle,
}

/// エージェントのフックからの報告（Claude Code の `UserPromptSubmit`・`PermissionRequest`・`Stop`・`SessionEnd` に当たる）。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Report {
    Prompt,
    Permission,
    Stop,
    End,
}

/// 状態が変わったこと。`state` が None なら、エージェントがいなくなった（終わった・ターミナルを閉じた）。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentChange {
    pub terminal: String,
    pub task: String,
    pub panel: String,
    pub state: Option<AgentState>,
    /// 前の状態（ターンの終わり = 作業中か待ちから入力待ちへ、を見分けるため）
    pub before: Option<AgentState>,
    /// 開いた側が渡した設定の文脈（リポジトリ・タスク・エージェント。この crate は中身を見ない）
    pub context: serde_json::Value,
}

/// 状態が変わったときに呼ばれる口（ADE が付け、カード・バッジ・通知・フックに流す）。
pub type AgentObserver = Arc<dyn Fn(&AgentChange) + Send + Sync>;

/// 合図を受けた後の状態。変わらなければ None。通知の文（`Notice`）は状態を変えない。
pub fn after_signal(now: Option<&AgentState>, signal: &Signal, notice: Option<&str>) -> Option<AgentState> {
    let next = match signal {
        Signal::Working => AgentState::Working,
        Signal::Idle | Signal::TitleIdle => AgentState::Idle,
        Signal::Blocked { .. } => AgentState::Waiting { message: notice.map(String::from) },
        Signal::Notice(_) => return None,
    };
    // 待ちの間に来た題名の「入力待ち」の印は、待ちを解かない（Claude は確認を出している間も題名が ✳）。
    // OSC 7501 の idle・clear（Codex の信頼の確認の後など）は解く
    if matches!(now, Some(AgentState::Waiting { .. })) && matches!(signal, Signal::TitleIdle) {
        return None;
    }
    (now != Some(&next)).then_some(next)
}

/// フックの報告を受けた後の状態。`End` は None（いなくなった）を返すので、外側の Option で「変わらない」を表す。
pub fn after_report(now: Option<&AgentState>, report: &Report, message: Option<String>) -> Option<Option<AgentState>> {
    let next = match report {
        Report::Prompt => Some(AgentState::Working),
        Report::Permission => Some(AgentState::Waiting { message }),
        Report::Stop => Some(AgentState::Idle),
        Report::End => None,
    };
    (now != next.as_ref()).then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_is_cleared_by_work_but_not_by_the_idle_title() {
        let waiting = AgentState::Waiting { message: None };
        assert_eq!(after_signal(Some(&waiting), &Signal::TitleIdle, None), None, "確認を出している間の ✳ では解かない");
        assert_eq!(
            after_signal(Some(&waiting), &Signal::Idle, None),
            Some(AgentState::Idle),
            "OSC 7501 の idle・clear では解く"
        );
        assert_eq!(after_signal(Some(&AgentState::Working), &Signal::TitleIdle, None), Some(AgentState::Idle));
        assert_eq!(
            after_signal(Some(&waiting), &Signal::Working, None),
            Some(AgentState::Working),
            "答えて動き出したら解く"
        );
        assert_eq!(after_signal(Some(&AgentState::Working), &Signal::Idle, None), Some(AgentState::Idle));
        assert_eq!(after_signal(Some(&AgentState::Idle), &Signal::Idle, None), None, "同じなら変わらない");
        assert_eq!(
            after_signal(None, &Signal::Blocked { kind: Some("permission".into()) }, Some("Approval requested: ls")),
            Some(AgentState::Waiting { message: Some("Approval requested: ls".into()) })
        );
        assert_eq!(after_signal(None, &Signal::Notice("x".into()), None), None);
    }

    #[test]
    fn reports_from_hooks() {
        assert_eq!(after_report(None, &Report::Prompt, None), Some(Some(AgentState::Working)));
        assert_eq!(
            after_report(Some(&AgentState::Working), &Report::Permission, Some("Edit".into())),
            Some(Some(AgentState::Waiting { message: Some("Edit".into()) }))
        );
        assert_eq!(after_report(Some(&AgentState::Idle), &Report::Stop, None), None);
        assert_eq!(after_report(Some(&AgentState::Idle), &Report::End, None), Some(None));
        assert_eq!(after_report(None, &Report::End, None), None);
    }
}
