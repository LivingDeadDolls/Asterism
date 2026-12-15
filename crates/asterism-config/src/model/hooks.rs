use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::notifications::AgentEvent;

/// エージェントのイベントで実行するもの。run と webhook のどちらか、または両方
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    pub event: AgentEvent,
    /// エージェント名の glob
    #[serde(default = "any")]
    pub agent: String,
    /// リポジトリ名の glob
    #[serde(default = "any")]
    pub repo: String,
    /// worktree で実行するシェルコマンド。イベントは環境変数 ASTERISM_EVENT で渡す
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    /// イベントを JSON で POST する URL
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
    #[serde(default = "timeout")]
    pub timeout_secs: u32,
}

fn any() -> String {
    "*".into()
}

fn timeout() -> u32 {
    30
}

/// フック
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Hooks {
    pub on: Vec<Hook>,
}
