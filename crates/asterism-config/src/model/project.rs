use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// プロジェクト（リポジトリ）
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Project {
    /// サイドバーに出すアイコン画像。リポジトリからの相対パスか絶対パス。省略するとリポジトリの favicon やロゴを自動で探す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}
