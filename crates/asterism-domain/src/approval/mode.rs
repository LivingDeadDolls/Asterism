use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::rule::RuleAction;

/// ルールに一致しなかったときの既定の振る舞い。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalMode {
    /// すべて確認する
    #[default]
    Supervised,
    /// ファイル編集だけ自動で許可する
    AutoAcceptEdits,
    /// すべて自動で許可する
    FullAccess,
}

impl ApprovalMode {
    pub fn fallback(self, kind: &str) -> RuleAction {
        match self {
            ApprovalMode::Supervised => RuleAction::Ask,
            ApprovalMode::AutoAcceptEdits if kind == "edit" => RuleAction::Allow,
            ApprovalMode::AutoAcceptEdits => RuleAction::Ask,
            ApprovalMode::FullAccess => RuleAction::Allow,
        }
    }
}
