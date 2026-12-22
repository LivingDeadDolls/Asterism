use serde::Serialize;

use super::{mode::ApprovalMode, rule::RuleAction};
use asterism_kernel::layer::Layer;

/// 判定結果と、その根拠。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Decision {
    pub action: RuleAction,
    pub reason: Reason,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Reason {
    /// グローバルの locked deny に一致した
    Locked { index: usize },
    /// ルールに一致した
    Rule { layer: Layer, index: usize },
    /// どのルールにも一致せず、承認モードで決めた
    Mode { mode: ApprovalMode },
}
