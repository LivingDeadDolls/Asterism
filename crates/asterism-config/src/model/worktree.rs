use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CleanupPolicy {
    /// 削除するか確認する（対応済みにするときは、削除する項目を選択していない状態で表示します）
    #[default]
    Ask,
    /// 確認しない（対応済みにするときも、削除する項目を表示しません）
    Never,
    /// 削除を選択した状態で確認する（対応済みにするときは、削除する項目を選択した状態で表示します）
    Auto,
}

/// ワークツリーを作成した直後に行うセットアップです。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Setup {
    /// プロジェクトのフォルダからコピーするファイルです（glob）。例: `.env*`
    #[schemars(title = "コピーするファイル")]
    pub copy: Vec<String>,
    /// シンボリックリンクで共有するフォルダです。例: `node_modules`
    #[schemars(title = "共有するフォルダ")]
    pub symlink: Vec<String>,
    /// ワークツリーの中で順に実行するコマンドです。
    #[schemars(title = "コマンド")]
    pub commands: Vec<String>,
}

/// ワークツリーを削除する前に実行するコマンドです。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Teardown {
    /// ワークツリーの中で順に実行するコマンドです（`sh -c`）。失敗するとそこで停止します（ワークツリーは削除します）。例: `["docker compose down"]`
    #[schemars(title = "コマンド")]
    pub commands: Vec<String>,
}

/// ワークツリー
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Worktree {
    /// ワークツリーを置くフォルダです。新しいタスクの「場所」の初期値になります。
    /// 変数: `{repo}` `{slug}` `{agent}` `{date}` `{issue}`
    #[schemars(title = "場所", extend("x-project" = true))]
    pub root: String,
    /// ワークツリーのフォルダ名のテンプレートです。変数は「場所」と同じです。
    #[schemars(title = "ワークツリー名", extend("x-project" = true))]
    pub name_template: String,
    /// ブランチ名のテンプレートです。変数は「場所」と同じです。
    #[schemars(title = "ブランチ名", extend("x-project" = true))]
    pub branch_template: String,
    /// 新しいブランチの作成元です。
    #[schemars(title = "ベースブランチ", extend("x-project" = true))]
    pub base_ref: String,
    #[schemars(title = "セットアップ", extend("x-project" = true))]
    pub setup: Setup,
    /// ワークツリーを削除する前に実行するコマンドです（例: 動かしているサーバーの停止、一時ファイルの削除）。
    #[schemars(title = "削除前のコマンド", extend("x-project" = true))]
    pub teardown: Teardown,
    /// マージ後や対応済みにしたときの、ワークツリーとローカルブランチの削除の扱いです。
    #[schemars(title = "クリーンアップ")]
    pub cleanup: CleanupPolicy,
    /// push していないコミットがあるときは削除しません。
    #[schemars(title = "未 push なら削除しない")]
    pub block_if_unpushed: bool,
}

impl Default for Worktree {
    fn default() -> Self {
        Self {
            root: "~/.asterism/worktrees/{repo}".into(),
            name_template: "{slug}".into(),
            branch_template: "asterism/{slug}".into(),
            base_ref: "origin/HEAD".into(),
            setup: Setup::default(),
            teardown: Teardown::default(),
            cleanup: CleanupPolicy::Ask,
            block_if_unpushed: true,
        }
    }
}
