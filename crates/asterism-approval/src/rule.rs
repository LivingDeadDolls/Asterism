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

/// `[[approval.rules]]` の 1 件です。省略した条件は、何にでも一致します。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApprovalRule {
    /// エージェント名の glob です。例: `"claude"`、`"*"`
    #[serde(default = "any")]
    pub agent: String,
    /// ツールの種類（read / edit / delete / move / search / execute / think / fetch / other）です。省略するとすべての種類に一致します。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// コマンドの glob です。allow は、シェルの制御記号を含むコマンドには一致しません。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// 対象パスの glob です。allow はすべてのパスが一致したとき、deny / ask は 1 つでも一致したときに成立します。allow は、省略しても作業フォルダの外のパス（`..` を含むものも）には一致しません。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    pub action: RuleAction,
    /// グローバル階層の deny にだけ付けられます。付けると、下の階層から上書きできなくなります。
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
