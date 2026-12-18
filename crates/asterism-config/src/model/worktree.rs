use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CleanupPolicy {
    /// 削除を提案する（対応済みにするときは、片付けの項目を選ばない状態で出す）
    #[default]
    Ask,
    /// 提案しない（対応済みにするときも片付けの項目を出さない）
    Never,
    /// 削除する前提で提案する（対応済みにするときは、片付けの項目を選んだ状態で出す）
    Auto,
}

/// worktree を作った直後の準備
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Setup {
    /// 元のチェックアウトからコピーするファイルの glob。例: `[".env*"]`
    #[schemars(title = "コピーするファイル")]
    pub copy: Vec<String>,
    /// シンボリックリンクで共有するディレクトリ。例: `["node_modules"]`
    #[schemars(title = "共有するディレクトリ")]
    pub symlink: Vec<String>,
    /// worktree の中で順に実行するコマンド
    #[schemars(title = "コマンド")]
    pub commands: Vec<String>,
}

/// ワークツリーを消す前に流すもの
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Teardown {
    /// worktree の中で順に実行するコマンド（`sh -c`）。失敗したらそこで止める（ワークツリーは消す）。例: `["docker compose down"]`
    #[schemars(title = "コマンド")]
    pub commands: Vec<String>,
}

/// worktree
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Worktree {
    /// 置き場所（タスク作成の「場所」の初期値）。変数: {repo} {slug} {agent} {date} {issue}
    #[schemars(title = "置き場所", extend("x-project" = true))]
    pub root: String,
    /// ワークツリー名（置き場所の下のディレクトリ名）のテンプレート。変数は root と同じ
    #[schemars(title = "ワークツリー名", extend("x-project" = true))]
    pub name_template: String,
    /// ブランチ名のテンプレート。変数は root と同じ
    #[schemars(title = "ブランチ名", extend("x-project" = true))]
    pub branch_template: String,
    /// 分岐元の ref
    #[schemars(title = "分岐元", extend("x-project" = true))]
    pub base_ref: String,
    #[schemars(title = "作った直後の準備", extend("x-project" = true))]
    pub setup: Setup,
    /// ワークツリーを消す前の後片付け（setup の削除時版。例: 動かしているサーバーを止める・一時ファイルを消す）
    #[schemars(title = "消す前の後片付け", extend("x-project" = true))]
    pub teardown: Teardown,
    /// マージ後や対応済みにしたときの、ワークツリーとローカルブランチの片付け
    #[schemars(title = "片付け")]
    pub cleanup: CleanupPolicy,
    /// 未 push のコミットがあれば削除しない
    #[schemars(title = "未 push なら消さない")]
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
