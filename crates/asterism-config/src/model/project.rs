use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// プロジェクト（リポジトリ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Project {
    /// サイドバーに出す名前。省略するとフォルダ名（タスクの ID などに使う名前は変わらない）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// サイドバーに出すアイコン画像。リポジトリからの相対パスか絶対パス。省略する（か読めない）と、GitHub の持ち主のアバター（git の origin、フォークなら upstream）、リポジトリの favicon・icon・logo の順に探す
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Asterism から git init したとき、続けて空の最初のコミットを作る（コミットが無いとワークツリーもブランチも作れないため）
    pub initial_commit: bool,
}

impl Default for Project {
    fn default() -> Self {
        Self { name: None, icon: None, initial_commit: true }
    }
}
