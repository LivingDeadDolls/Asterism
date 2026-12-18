use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use asterism_kernel::layer::Layer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Allow,
    Deny,
    Ask,
}

/// `[[approval.rules]]` の 1 件。省略した条件は「何にでも一致する」。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApprovalRule {
    /// エージェント名の glob。例: `"claude"`, `"*"`
    #[serde(default = "any")]
    pub agent: String,
    /// ACP の tool kind（read / edit / delete / move / search / execute / think / fetch / other）。省略で全種類
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// コマンドの glob。allow はシェルの制御記号を含むコマンドには一致しない
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// 対象パスの glob。allow は全パスの一致、deny / ask は 1 つでも一致で成立。allow は省いても、作業フォルダの外のパス（`..` を含むものも）には一致しない
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    pub action: RuleAction,
    /// グローバル階層の deny だけに付けられる。下の階層から上書きできなくなる
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
}

fn any() -> String {
    "*".into()
}

/// どの階層の何番目のルールかを覚えたルール。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScopedRule {
    pub layer: Layer,
    pub index: usize,
    pub rule: ApprovalRule,
}
