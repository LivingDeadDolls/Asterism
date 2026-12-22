//! git の port。実装は asterism-adapter-git（`git` コマンドを呼ぶ）。この crate は I/O を持たない。

use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 消す前に知らせる、失われるかもしれない変更（画面の `WorktreeStatus` と同じ形）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeStatus {
    /// まだコミットしていない変更（追跡していないファイルを含む）の数
    pub uncommitted: usize,
    /// このブランチにしかないコミット（ほかのブランチにもリモートにも無い）の数。ブランチを消すと失われる
    pub unpushed: usize,
    /// ワークツリーのサブモジュールにしか無いコミット（HEAD・ブランチ・stash・タグから辿れて、リモートのブランチと shallow で取った境目からは辿れない。取ってきただけのタグも、手元で打ったものと見分けられないので含む）の数。
    /// サブモジュールの git dir ごと消えるので、ワークツリーを消すと失われる
    #[serde(default)]
    pub submodule_unpushed: usize,
    /// そのコミットがあるかを数えられなかったサブモジュール（の一覧）の数
    #[serde(default)]
    pub submodule_unknown: usize,
    pub worktree_exists: bool,
    pub branch_exists: bool,
    /// その場所のワークツリーが今いるブランチ（detached HEAD・ワークツリーが無いときは None）。
    /// 同じ場所を別のタスクが使い直したかを、記録と照らして見分けるのに使う
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    /// 同じ場所を別のタスクが結び付けている（このタスクのワークツリーではない。core が記録から決める）
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taken: bool,
}

/// ワークツリーを作成した直後のセットアップ（設定 `worktree.setup` と同じ形）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Setup {
    /// 元のチェックアウトからコピーするファイルの glob（リポジトリからの相対）。例: `[".env*"]`
    pub copy: Vec<String>,
    /// シンボリックリンクで共有するディレクトリ（リポジトリからの相対）。例: `["node_modules"]`
    pub symlink: Vec<String>,
    /// ワークツリーの中で順に実行するコマンド（`sh -c`）。失敗したらそこで停止します
    pub commands: Vec<String>,
}

/// 準備の結果。失敗してもワークツリーは消さない（中を見て直せるように）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetupReport {
    pub copied: Vec<String>,
    pub linked: Vec<String>,
    /// 実行したコマンドと、その出力の末尾
    pub ran: Vec<CommandRun>,
    /// 失敗したもの（あればここで止めた）
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CommandRun {
    pub command: String,
    pub ok: bool,
    pub output: String,
}

/// 作ったワークツリーの分岐元。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Base {
    /// 指定した ref（例: `origin/HEAD`）から
    Ref { name: String },
    /// 指定した ref が無いので、今の HEAD（作ったときのコミット）から
    Head { commit: String },
    /// コミットが 1 つもないリポジトリなので、空のブランチ（`--orphan`）で
    Orphan,
}

/// git を呼ぶ口。どの操作も、`root` が git のリポジトリの一番上でなければ失敗する
/// （git は親フォルダへ遡るので、git でないフォルダで別のリポジトリを書き換えないように）。
pub trait Git: Send + Sync {
    /// `base` の ref から `branch` を作り、`path` にワークツリーを作る。ref が無ければ HEAD、コミットが無ければ空のブランチ。
    fn add_worktree(&self, root: &Path, path: &Path, branch: &str, base: &str) -> Result<Base, String>;
    /// `path` が None なら、コミットしていない変更は数えない（ブランチだけを見る）
    fn status(&self, root: &Path, path: Option<&Path>, branch: &str) -> Result<WorktreeStatus, String>;
    /// `git worktree remove`（force はコミットしていない変更があっても消す。サブモジュールにしか無いコミットがある・数えられない
    /// ときは、`drop_submodule_commits` でなければ force でも消さない）
    fn remove_worktree(
        &self,
        root: &Path,
        path: &Path,
        force: bool,
        drop_submodule_commits: bool,
    ) -> Result<(), String>;
    /// `git branch -d`（force なら `-D`）
    fn delete_branch(&self, root: &Path, branch: &str, force: bool) -> Result<(), String>;
    /// 作った直後の準備（コピー・リンク・コマンド）
    fn setup(&self, root: &Path, path: &Path, setup: &Setup) -> SetupReport;
    /// 2 つのパスが同じ場所か（実体のパスで比べる: /tmp と /private/tmp、末尾の /、`..` を含む書き方。まだ無い・もう無い場所も比べる）
    fn same_place(&self, a: &Path, b: &Path) -> bool;
    /// `path` が `root` のリポジトリのワークツリー（本体を含む）として今あるか。消えた・別のリポジトリが同じ場所に置いたものは false
    fn is_worktree_of(&self, root: &Path, path: &Path) -> bool;
}
