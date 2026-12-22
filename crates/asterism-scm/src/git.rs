//! git を呼ぶ口（port）と、やり取りする型。
//! 出力の読み取り（`parse`）はこの crate で行い、adapter は git の生の出力を返すだけにする。

use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 変更の種類。`?` はまだ git に追加していないファイル（エージェントが作ったばかりのものなど）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ChangeKind {
    M,
    A,
    D,
    R,
    #[serde(rename = "?")]
    Untracked,
}

/// ベースからの変更があるファイル。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub path: String,
    pub kind: ChangeKind,
    /// 名前を変えたときの前の名前
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_path: Option<String>,
}

/// `git status` の 1 行（ステージ済みか、まだか）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StatusEntry {
    pub path: String,
    pub kind: ChangeKind,
    pub staged: bool,
    /// 名前を変えた（R）ときの前の名前（ステージを外すとき、前の名前の削除も一緒に外すため。写した C では残さない）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub old_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Commit {
    pub hash: String,
    pub subject: String,
}

/// 衝突で止まっている途中の操作（`git <これ> --abort`・`--continue` で終える）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Operation {
    Merge,
    Rebase,
    CherryPick,
    Revert,
}

impl Operation {
    /// git のサブコマンドの名前
    pub fn git_name(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Rebase => "rebase",
            Self::CherryPick => "cherry-pick",
            Self::Revert => "revert",
        }
    }
}

/// 衝突したファイルで使う側。rebase では ours が取り込み先（上流）、theirs が自分のコミット
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Ours,
    Theirs,
}

/// 差分の出し方（設定 `diff.context_lines`・`diff.ignore_whitespace`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiffOptions {
    /// 変更の前後に出す行数（None なら git の既定）
    pub context: Option<u32>,
    /// 空白だけの違いを無視する（`git diff -w`）
    pub ignore_whitespace: bool,
    /// 名前を変えたファイルの前の名前（両方を渡して比べる。新しい名前だけだと全行が足したことになる）
    pub old_file: Option<String>,
}

/// git を呼ぶ口。どの操作も、`dir` が git の作業ツリーの一番上でなければ失敗する
/// （git は親フォルダへ遡るので、別のリポジトリを読み書きしないように）。
pub trait ScmGit: Send + Sync {
    /// 今のブランチ名（ブランチに居なければ None）
    fn branch(&self, dir: &Path) -> Result<Option<String>, String>;
    /// `base` と HEAD の分岐点のコミット。`base` が無い・HEAD にコミットが無い・共通の祖先が無いときは None
    fn merge_base(&self, dir: &Path, base: &str) -> Result<Option<String>, String>;
    /// `git diff --name-status -z -M <from>`（作業ツリーとの差。まだ追加していないファイルは入らない）
    fn name_status(&self, dir: &Path, from: &str) -> Result<Vec<u8>, String>;
    /// まだ git に追加していないファイル（.gitignore のものは除く）
    fn untracked(&self, dir: &Path) -> Result<Vec<String>, String>;
    /// 作業ツリーのファイル: 追跡しているものと、まだ追加していないもの（.gitignore のものは除く）。中にファイルの無いフォルダは末尾に `/` を付けて入れる
    fn files(&self, dir: &Path) -> Result<Vec<String>, String>;
    /// 1 ファイルの差分（unified diff の生のテキスト）。`untracked` なら空のファイルとの差
    fn file_diff(
        &self,
        dir: &Path,
        from: &str,
        file: &str,
        untracked: bool,
        opts: &DiffOptions,
    ) -> Result<String, String>;
    /// 作業ツリーのファイルの中身から文字列を探す（大文字小文字を区別しない。バイナリと .gitignore のものは除く）。
    /// `git grep -z -n -I -i -F --untracked` の生の出力（見つからなければ空）と、大きすぎて途中で読むのをやめたか
    fn grep(&self, dir: &Path, query: &str) -> Result<(Vec<u8>, bool), String>;
    /// `git status --porcelain=v1 -z`
    fn status(&self, dir: &Path) -> Result<Vec<u8>, String>;
    /// ステージ済みの中身: `git diff-index --cached --raw -z --no-abbrev HEAD`（コミットが無ければ空のツリーと比べる）。
    /// パス・モード・前後の blob を含み、名前の変更の検出に左右されない
    fn staged_raw(&self, dir: &Path) -> Result<Vec<u8>, String>;
    /// `from..HEAD` のコミット（新しい順）。`from` が None なら HEAD までの全部（コミットが無ければ空）
    fn log(&self, dir: &Path, from: Option<&str>) -> Result<Vec<Commit>, String>;
    /// `base` に対して HEAD が (先に進んでいる数, 遅れている数)
    fn ahead_behind(&self, dir: &Path, base: &str) -> Result<(usize, usize), String>;
    /// コミットする。`all` なら、まだ追加していないファイルも含めて全部。`amend` なら直前のコミットを直す
    /// （メッセージが空なら直前のメッセージのまま）。戻り値はコミットのハッシュ
    fn commit(&self, dir: &Path, message: &str, all: bool, amend: bool) -> Result<String, String>;
    /// ファイルをステージする（`git add`）か、ステージを外す（`stage` が false。ファイルの変更は残す）
    fn stage(&self, dir: &Path, files: &[String], stage: bool) -> Result<(), String>;
    /// 今のブランチを `remote` に push し、追跡するブランチにする
    fn push(&self, dir: &Path, remote: &str) -> Result<(), String>;
    /// 途中の操作（merge・rebase・cherry-pick・revert）。無ければ None
    fn operation(&self, dir: &Path) -> Result<Option<Operation>, String>;
    /// 途中の操作の対象を git が書き留めたもの（MERGE_HEAD・CHERRY_PICK_HEAD・REVERT_HEAD、rebase は onto と始める前の HEAD と始めたブランチ）。
    /// 同じ種類の別の操作（マージを中止して別のブランチをマージした）を見分けるのに使う
    fn operation_target(&self, dir: &Path, op: Operation) -> Result<String, String>;
    /// 競合しているファイルの索引の各段（`git ls-files -u -z`。モード・blob・段・パス）。競合が無ければ空
    fn unmerged(&self, dir: &Path) -> Result<Vec<u8>, String>;
    /// 衝突したファイルを片方の版にしてステージする。その側で消えていたら、ファイルを消す（`git rm`）
    fn take_side(&self, dir: &Path, file: &str, side: Side) -> Result<(), String>;
    /// 途中の操作を中止する（`abort`）か、続ける（`--continue`。コミットのメッセージは git の既定のまま）
    fn finish(&self, dir: &Path, op: Operation, abort: bool) -> Result<(), String>;
    /// コミットのメッセージを作るための差分（`git diff --stat -p -M`）。`cached` ならステージ済み、でなければ `from` と作業ツリーの差に、
    /// まだ追加していないファイルの空のファイルとの差を足す。`exclude`（リポジトリの一番上からの git の glob）に当たるファイルは除く。
    /// `max` バイトを超えたら読むのをやめ、true を返す
    fn change_text(
        &self,
        dir: &Path,
        from: &str,
        cached: bool,
        exclude: &[String],
        max: usize,
    ) -> Result<(String, bool), String>;
}

/// コミットが 1 つも無いブランチの比べる先（空のツリー）。
/// shortcut: SHA-1 のリポジトリの値。SHA-256 のリポジトリに対応するときは `git hash-object -t tree /dev/null` で求める。
pub const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
