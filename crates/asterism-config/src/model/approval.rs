use asterism_domain::approval::{mode::ApprovalMode, rule::ApprovalRule};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 承認
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Approval {
    /// ルールに一致しなかったときの既定の振る舞い
    pub mode: ApprovalMode,
    /// 承認ルール。全階層を連結し、locked deny → タスク → リポジトリ → グローバルの順に評価する
    pub rules: Vec<ApprovalRule>,
    /// 承認待ちになったら通知する
    pub notify_on_request: bool,
}

impl Default for Approval {
    fn default() -> Self {
        Self { mode: ApprovalMode::Supervised, rules: vec![], notify_on_request: true }
    }
}
