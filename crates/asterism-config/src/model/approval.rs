//! 承認の設定（`[approval]`）。判定（asterism-approval）とは別に、設定ファイルの形として型を持つ（K3 の案 A）。
//! 判定の型への詰め替えは組み立て役（asterism-core の `approval`）が行い、形がずれたらコンパイルとテストで分かる。

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 承認
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Approval {
    /// ルールに一致しなかったときの既定の振る舞い
    #[schemars(title = "承認の方法", extend("x-project" = true))]
    pub mode: ApprovalMode,
    /// 承認ルール。全階層を連結し、locked deny → タスク → リポジトリ → グローバルの順に評価する
    #[schemars(title = "ルール", extend("x-project" = true))]
    pub rules: Vec<ApprovalRule>,
    /// 承認待ちになったら通知する
    #[schemars(title = "承認待ちを通知する")]
    pub notify_on_request: bool,
}

impl Default for Approval {
    fn default() -> Self {
        Self { mode: ApprovalMode::Supervised, rules: vec![], notify_on_request: true }
    }
}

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
    #[schemars(title = "エージェント")]
    pub agent: String,
    /// ACP の tool kind（read / edit / delete / move / search / execute / think / fetch / other）。省略で全種類
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "種類")]
    pub kind: Option<String>,
    /// コマンドの glob。allow はシェルの制御記号を含むコマンドには一致しない
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "コマンド")]
    pub command: Option<String>,
    /// 対象パスの glob。allow は全パスの一致、deny / ask は 1 つでも一致で成立。allow は省いても、作業フォルダの外のパス（`..` を含むものも）には一致しない
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(title = "パス")]
    pub paths: Vec<String>,
    #[schemars(title = "動作")]
    pub action: RuleAction,
    /// グローバル階層の deny だけに付けられる。下の階層から上書きできなくなる
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(title = "固定")]
    pub locked: bool,
}

fn any() -> String {
    "*".into()
}
