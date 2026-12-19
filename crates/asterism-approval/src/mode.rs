use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{matcher::outside, request::PermissionRequest, rule::RuleAction};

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
    pub fn fallback(self, req: &PermissionRequest) -> RuleAction {
        match self {
            ApprovalMode::Supervised => RuleAction::Ask,
            // 作業フォルダの外のパスを含む編集は聞く（Claude Code の acceptEdits と同じ。paths を省いた allow と同じ扱い）
            ApprovalMode::AutoAcceptEdits if req.kind == "edit" && !req.paths.iter().any(|p| outside(p)) => {
                RuleAction::Allow
            }
            ApprovalMode::AutoAcceptEdits => RuleAction::Ask,
            ApprovalMode::FullAccess => RuleAction::Allow,
        }
    }
}
