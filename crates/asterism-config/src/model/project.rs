use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// プロジェクト（リポジトリ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Project {
    /// サイドバーに出す名前。省略するとフォルダ名（タスクの ID などに使う名前は変わらない）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "表示名", extend("x-project" = true))]
    pub name: Option<String>,
    /// サイドバーに出すアイコン画像。リポジトリからの相対パスか絶対パス。省略する（か読めない）と、GitHub の持ち主のアバター（git の origin、フォークなら upstream）、リポジトリの favicon・icon・logo の順に探す
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "アイコン", extend("x-project" = true))]
    pub icon: Option<String>,
    /// Issue のあるリポジトリ（`owner/name`。GitHub Enterprise なら `host/owner/name`）。タスク作成で Issue を番号だけで取り込むときはここから読み、
    /// ほかのリポジトリの Issue を取り込んだときに知らせる。省略すると git の origin のリポジトリ
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^([A-Za-z0-9.-]+/)?[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$"))]
    #[schemars(title = "Issue のリポジトリ", extend("x-project" = true))]
    pub issue_repo: Option<String>,
    /// Asterism から git init したとき、続けて空の最初のコミットを作る（コミットが無いとワークツリーもブランチも作れないため）
    #[schemars(title = "最初のコミットを作る", extend("x-project" = true))]
    pub initial_commit: bool,
}

impl Default for Project {
    fn default() -> Self {
        Self { name: None, icon: None, issue_repo: None, initial_commit: true }
    }
}
