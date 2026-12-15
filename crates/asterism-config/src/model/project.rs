use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// プロジェクト（リポジトリ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Project {
    /// サイドバーに出すアイコン画像。リポジトリからの相対パスか絶対パス。省略するとリポジトリの favicon やロゴを自動で探す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Asterism から git init したとき、続けて空の最初のコミットを作る（コミットが無いとワークツリーもブランチも作れないため）
    pub initial_commit: bool,
}

impl Default for Project {
    fn default() -> Self {
        Self { icon: None, initial_commit: true }
    }
}
