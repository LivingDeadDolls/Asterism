use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// プロジェクト（リポジトリ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Project {
    /// サイドバーに表示する名前です。省略するとフォルダ名を使います（タスクの ID などに使う名前は変わりません）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "表示名", extend("x-project" = true))]
    pub name: Option<String>,
    /// サイドバーに表示するアイコン画像です。プロジェクトのフォルダからの相対パスか絶対パスで指定します。省略した場合（または読めない場合）は、GitHub のオーナーのアバター（git の origin、フォークなら upstream）、プロジェクトのフォルダの favicon・icon・logo の順に探します。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "アイコン", extend("x-project" = true))]
    pub icon: Option<String>,
    /// Issue のあるリポジトリです（`owner/name`）。空にすると Git の origin のリポジトリを使います。
    /// GitHub Enterprise なら `host/owner/name` です。新しいタスクで Issue を番号だけでインポートするときはここから読み込み、ほかのリポジトリの Issue をインポートしたときは警告を表示します。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^([A-Za-z0-9.-]+/)?[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$"))]
    #[schemars(title = "Issue のリポジトリ", extend("x-project" = true))]
    pub issue_repo: Option<String>,
    /// Asterism から git init したとき、続けて空の最初のコミットを作成します（コミットが無いと、ワークツリーもブランチも作成できないため）。
    #[schemars(title = "最初のコミットを作成", extend("x-project" = true))]
    pub initial_commit: bool,
}

impl Default for Project {
    fn default() -> Self {
        Self { name: None, icon: None, issue_repo: None, initial_commit: true }
    }
}
