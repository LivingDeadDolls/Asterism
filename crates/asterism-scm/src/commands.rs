//! ソース管理のコマンド（`scm.*`）。引数のパスは呼ぶ側が明示で渡す（タスクやワークツリーの記録は読まない）。

use std::path::{Component, Path, PathBuf};

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    git::{Change, ChangeKind, DiffOptions, EMPTY_TREE, Operation, ScmGit},
    parse,
};

/// どのコマンドにも付く、作業ツリーとベース。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct TreeArgs {
    /// ワークツリー（作業ツリーの一番上）の絶対パス
    path: String,
    /// 比べるベース（ワークツリーを作成したときのベースブランチ）。無い・見つからなければ HEAD、コミットが無ければ空のツリーと比べます
    #[serde(default)]
    base: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DiffArgs {
    path: String,
    #[serde(default)]
    base: Option<String>,
    /// 作業ツリーからの相対パス
    file: String,
    /// まだ git に追加していないファイル（空のファイルとの差を表示する）
    #[serde(default)]
    untracked: bool,
    /// 変更の前後に表示する行数（設定 `diff.context_lines`）
    #[serde(default)]
    context: Option<u32>,
    /// 空白だけの違いを無視する（設定 `diff.ignore_whitespace`）
    #[serde(default)]
    ignore_whitespace: bool,
    /// 名前を変えたファイルの前の名前（`scm.changes` の oldPath）
    #[serde(default)]
    old_file: Option<String>,
}

/// `scm.files` の引数。作業ツリーのファイルを名前順に返します（.gitignore の対象を除き、中にファイルの無いフォルダは末尾に / を付けます）。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PathArgs {
    /// 作業ツリーの一番上の絶対パス
    path: String,
}

/// `scm.commit` の引数。amend で直前のコミットを修正できます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CommitArgs {
    path: String,
    message: String,
    /// まだ追加していないファイルも含めて全部コミットする（false ならステージ済みだけ）
    #[serde(default = "yes")]
    all: bool,
    /// 直前のコミットを修正する（メッセージが空なら直前のメッセージのまま）
    #[serde(default)]
    amend: bool,
    /// 呼び出し元が見ていたステージ済みの印（`scm.status` の stagedId）。指定すると、今のステージ済み（パス・中身・名前の変更）と違うときはコミットしません
    #[serde(default)]
    staged_id: Option<String>,
}

/// `scm.stage`・`scm.unstage` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StageArgs {
    path: String,
    /// 作業ツリーからの相対パス
    files: Vec<String>,
}

/// `scm.search` の引数。作業ツリーのファイルの中身から文字列を検索します（.gitignore の対象とバイナリは除きます）。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SearchArgs {
    path: String,
    /// 検索する文字列（そのまま。大文字小文字は区別しない）
    query: String,
    /// 返す行の数の上限（既定 500）
    #[serde(default)]
    limit: Option<usize>,
}

/// `scm.push` の引数。今のブランチを push し、追跡するブランチに設定します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PushArgs {
    path: String,
    #[serde(default = "origin")]
    remote: String,
    /// 表示していたブランチ。今のブランチと違えば断る（ターミナルで git switch したあと、表示と違うブランチを push しない）
    #[serde(default)]
    branch: Option<String>,
}

fn yes() -> bool {
    true
}

fn origin() -> String {
    "origin".into()
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

/// この crate のコマンド（画面と CLI が使う。パレットには出さない）。
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<TreeArgs>("scm.changes", "変更のあるファイル"),
        spec::<DiffArgs>("scm.diff", "ファイルの差分"),
        spec::<TreeArgs>("scm.status", "ワークツリーの状態"),
        spec::<CommitArgs>("scm.commit", "コミット"),
        spec::<StageArgs>("scm.stage", "変更をステージ"),
        spec::<StageArgs>("scm.unstage", "変更のステージング解除"),
        spec::<PushArgs>("scm.push", "現在のブランチを push"),
        spec::<SearchArgs>("scm.search", "ファイルの中身を検索"),
        spec::<PathArgs>("scm.files", "ファイルの一覧"),
    ]
}

pub fn run(git: &dyn ScmGit, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "scm.changes" => {
            let a: TreeArgs = parse_args(args)?;
            let dir = absolute(&a.path)?;
            let from = from(git, &dir, a.base.as_deref())?;
            Ok(json!(changes(git, &dir, &from)?))
        }
        "scm.diff" => {
            let a: DiffArgs = parse_args(args)?;
            let dir = absolute(&a.path)?;
            let file = relative(&a.file)?;
            let from = from(git, &dir, a.base.as_deref())?;
            let old_file = a.old_file.as_deref().map(relative).transpose()?.map(String::from);
            let opts = DiffOptions { context: a.context, ignore_whitespace: a.ignore_whitespace, old_file };
            let text = git.file_diff(&dir, &from, file, a.untracked, &opts).map_err(failed)?;
            let mut out = json!(parse::unified(file, &text));
            // 比べた先のコミット（外部の diff ツールで、ベースの側を `git show <from>:<file>` で出すため）。空のツリーなら null
            out["from"] = if from == EMPTY_TREE { Value::Null } else { json!(from) };
            Ok(out)
        }
        "scm.status" => {
            let a: TreeArgs = parse_args(args)?;
            let dir = absolute(&a.path)?;
            // 読む前後でステージ済みの印（HEAD・ブランチも入る）を比べ、読んでいる間にステージ・コミットされたら全部を読み直す。
            // 古い一覧・コミットの一覧に新しい印を付けると、表示に無いファイルの全部コミットや、表示に無いコミットの amend が照合を通る
            for _ in 0..3 {
                let before = staged_id(git, &dir)?;
                let mut out = read_status(git, &dir, a.base.as_deref())?;
                // 途中の操作の印も比べる（読んでいる間にターミナルで操作を終えた・始めたら、古い印を返さない）
                if staged_id(git, &dir)? == before && json!(operation_id(git, &dir)?) == out["operationId"] {
                    // ステージ済みの中身の印（scm.commit に渡すと、読んだあとに変わっていれば断る）
                    out["stagedId"] = json!(before);
                    return Ok(out);
                }
            }
            Err(CommandError::new(
                ErrorCode::Failed,
                "ステージ済みのファイルが変わり続けているため、状態を読めません。少し待ってから読み直してください",
            ))
        }
        "scm.commit" => {
            let a: CommitArgs = parse_args(args)?;
            if a.message.trim().is_empty() && !a.amend {
                return Err(CommandError::new(ErrorCode::InvalidArgs, "コミットのメッセージが空です"));
            }
            let dir = absolute(&a.path)?;
            let raw = git.status(&dir).map_err(failed)?;
            // 画面を読んだあとにターミナルで git add・git reset・git rm されると、表示にないファイル・中身・削除までコミットに入る
            if let Some(seen) = a.staged_id
                && seen != staged_id(git, &dir)?
            {
                return Err(CommandError::new(
                    ErrorCode::Failed,
                    "ステージ済みのファイルが表示と異なります。最新の状態を確認してから、もう一度コミットしてください",
                ));
            }
            // 全部コミット（add -A）は、衝突の印（<<<<<<<）ごとファイルを解決済みにしてしまう
            if a.all && !parse::conflicts(&raw).is_empty() {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    "競合しているファイルがあります。先に解決してください",
                ));
            }
            let hash = git.commit(&dir, &a.message, a.all, a.amend).map_err(failed)?;
            Ok(json!({ "hash": hash }))
        }
        id @ ("scm.stage" | "scm.unstage") => {
            let a: StageArgs = parse_args(args)?;
            // 空の一覧は何もしない（git に空で渡すと、全部のステージ・全部の取り消しになる）
            if a.files.is_empty() {
                return Ok(Value::Null);
            }
            // 作業ツリーの外を指すパスは断る（git にオプションとして読ませないよう、`--` の後ろに渡すのは adapter）
            if let Some(bad) =
                a.files.iter().find(|f| f.is_empty() || Path::new(f).is_absolute() || f.split('/').any(|p| p == ".."))
            {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("{bad} にはワークツリーからの相対パスを指定してください"),
                ));
            }
            let dir = absolute(&a.path)?;
            let mut files = a.files;
            // 名前を変えたファイルは、前の名前の削除も一緒にステージする・外す（新しい名前だけだと、追加か削除だけが残る）。
            // ステージするときは未ステージの側の名前の変更、外すときはステージ済みの側のものを見る
            let staging = id == "scm.stage";
            let renamed: Vec<String> = parse::status(&git.status(&dir).map_err(failed)?)
                .into_iter()
                .filter(|e| e.staged != staging && files.contains(&e.path))
                .filter_map(|e| e.old_path)
                .collect();
            files.extend(renamed.into_iter().filter(|o| !files.contains(o)).collect::<Vec<_>>());
            git.stage(&dir, &files, id == "scm.stage").map_err(failed)?;
            Ok(Value::Null)
        }
        "scm.push" => {
            let a: PushArgs = parse_args(args)?;
            if a.remote.is_empty() || a.remote.starts_with('-') {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("リモート名に使えません: {:?}", a.remote),
                ));
            }
            let dir = absolute(&a.path)?;
            if let Some(want) = &a.branch {
                // ブランチに居なければ確かめない（git の push が断る）
                if let Some(now) = git.branch(&dir).map_err(failed)?.filter(|now| now != want) {
                    return Err(CommandError::new(
                        ErrorCode::Failed,
                        format!(
                            "今のブランチ（{now}）が表示（{want}）と異なります。最新の状態を確認してから、もう一度 push してください"
                        ),
                    ));
                }
            }
            git.push(&dir, &a.remote).map_err(failed)?;
            Ok(Value::Null)
        }
        "scm.search" => {
            let a: SearchArgs = parse_args(args)?;
            if a.query.trim().is_empty() {
                return Err(CommandError::new(ErrorCode::InvalidArgs, "検索する文字列が空です"));
            }
            let (raw, capped) = git.grep(&absolute(&a.path)?, &a.query).map_err(failed)?;
            let (matches, truncated) = parse::grep(&raw, a.limit.unwrap_or(500));
            Ok(json!({ "matches": matches, "truncated": truncated || capped }))
        }
        "scm.files" => {
            let a: PathArgs = parse_args(args)?;
            let mut files = git.files(&absolute(&a.path)?).map_err(failed)?;
            // 衝突中のファイルは段ごとに出るので 1 つにする
            files.sort();
            files.dedup();
            Ok(json!(files))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は asterism-scm のコマンドではありません"))),
    }
}

/// 比べる先: ベースとの分岐点 → HEAD → 空のツリー（コミットが 1 つも無いブランチ）。
fn from(git: &dyn ScmGit, dir: &Path, base: Option<&str>) -> Result<String, CommandError> {
    if let Some(b) = base
        && let Some(c) = git.merge_base(dir, b).map_err(failed)?
    {
        return Ok(c);
    }
    Ok(git.merge_base(dir, "HEAD").map_err(failed)?.unwrap_or_else(|| EMPTY_TREE.into()))
}

/// ステージ済みの中身（HEAD からの差の、パス・モード・blob）と HEAD を縮めた印。比べるだけなので、同じ core の中で同じ値になれば足りる。
/// HEAD も入れるのは、差が空のままターミナルでコミットされたときの amend を断るため。場所とブランチも入れるのは、
/// 画面が読んだあとにタスクの場所が別のワークツリーに替わった・ブランチを切り替えたとき、同じ HEAD・同じステージでも断るため
fn staged_id(git: &dyn ScmGit, dir: &Path) -> Result<String, CommandError> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    dir.hash(&mut h);
    git.branch(dir).map_err(failed)?.hash(&mut h);
    git.merge_base(dir, "HEAD").map_err(failed)?.hash(&mut h);
    h.write(&git.staged_raw(dir).map_err(failed)?);
    Ok(format!("{:016x}", h.finish()))
}

/// 途中の操作・競合の印（scm.status が返し、scm.resolve・scm.abort・scm.continue に渡すと、読んだあとに変わっていれば断る）。
/// 途中の操作も競合も無ければ None（stash の取り出しの競合は、操作なしで印がある）。
/// 種類と対象（operation_target）、ブランチと HEAD、競合しているファイルの各段の blob を縮める。確認を出したあとに、ターミナルで
/// 中止して別の操作（種類が違う・別のブランチで同じものをマージ）を始めた・rebase で次のコミットに進んで同じファイルがまた競合した
/// なら、その操作を中止・上書きしない
pub(crate) fn operation_id(git: &dyn ScmGit, dir: &Path) -> Result<Option<String>, CommandError> {
    operation_id_of(git, dir, git.operation(dir).map_err(failed)?)
}

/// 読んだ途中の操作 `op` の印（scm.status は、返す種類と同じ読み取りから作る）
fn operation_id_of(git: &dyn ScmGit, dir: &Path, op: Option<Operation>) -> Result<Option<String>, CommandError> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let unmerged = git.unmerged(dir).map_err(failed)?;
    if op.is_none() && unmerged.is_empty() {
        return Ok(None);
    }
    let mut h = DefaultHasher::new();
    op.hash(&mut h);
    if let Some(op) = op {
        git.operation_target(dir, op).map_err(failed)?.hash(&mut h);
    }
    git.branch(dir).map_err(failed)?.hash(&mut h);
    git.merge_base(dir, "HEAD").map_err(failed)?.hash(&mut h);
    h.write(&unmerged);
    Ok(Some(format!("{:016x}", h.finish())))
}

/// 状態（scm.status の stagedId 以外）。
fn read_status(git: &dyn ScmGit, dir: &Path, base: Option<&str>) -> Result<Value, CommandError> {
    let op = git.operation(dir).map_err(failed)?;
    let from = from(git, dir, base)?;
    // ベースが見つかるときだけ、ベースとの前後を数える
    let base = base.filter(|b| git.merge_base(dir, b).ok().flatten().is_some());
    let (ahead, behind) = match base {
        Some(b) => git.ahead_behind(dir, b).map_err(failed)?,
        None => (0, 0),
    };
    let commits = git.log(dir, (from != EMPTY_TREE).then_some(from.as_str())).map_err(failed)?;
    // 直前のコミットを直せるか: ベースがあれば、このブランチで足したコミットがあるとき（分岐元のコミットは直させない）。
    // ベースが無い（リポジトリ本体）なら、HEAD があるとき（HEAD..HEAD の一覧は空なので、一覧では決めない）
    let amendable = if base.is_some() { !commits.is_empty() } else { from != EMPTY_TREE };
    let raw = git.status(dir).map_err(failed)?;
    Ok(json!({
        "amendable": amendable,
        "branch": git.branch(dir).map_err(failed)?,
        "base": base,
        "ahead": ahead,
        "behind": behind,
        "changes": parse::status(&raw),
        "conflicts": parse::conflicts(&raw),
        // 衝突で止まっている merge・rebase など（stash の取り出しの衝突など、途中の操作が無いこともある）
        "operation": op,
        "operationId": operation_id_of(git, dir, op)?,
        "commits": commits,
    }))
}

/// ベースからの変更と、まだ追加していないファイル（エージェントが作ったばかりのものは、ここにしか出ない）。
fn changes(git: &dyn ScmGit, dir: &Path, from: &str) -> Result<Vec<Change>, CommandError> {
    let mut out = parse::name_status(&git.name_status(dir, from).map_err(failed)?);
    for path in git.untracked(dir).map_err(failed)? {
        if !out.iter().any(|c| c.path == path) {
            out.push(Change { path, kind: ChangeKind::Untracked, old_path: None });
        }
    }
    Ok(out)
}

pub(crate) fn parse_args<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))
}

pub(crate) fn failed(message: impl Into<String>) -> CommandError {
    CommandError::new(ErrorCode::Failed, message)
}

/// 絶対パスだけを受け付ける（相対パスは、どこから見るかで別の場所になるため）。
pub(crate) fn absolute(s: &str) -> Result<PathBuf, CommandError> {
    let p = Path::new(s);
    if p.is_absolute() {
        Ok(p.to_path_buf())
    } else {
        Err(CommandError::new(ErrorCode::InvalidArgs, format!("絶対パスで指定してください: {s}")))
    }
}

/// 作業ツリーの中の相対パスだけを受け付ける（`..` で外に出ない）。`-n` などは adapter が `--` の後ろに渡すのでオプションにならない。
/// `-` だけは `git diff --no-index` が標準入力と読むので断る
pub(crate) fn relative(s: &str) -> Result<&str, CommandError> {
    let p = Path::new(s);
    let inside = !s.is_empty() && s != "-" && p.components().all(|c| matches!(c, Component::Normal(_)));
    if inside {
        Ok(s)
    } else {
        Err(CommandError::new(ErrorCode::InvalidArgs, format!("ワークツリーの中の相対パスを指定してください: {s:?}")))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::git::{Commit, Side};

    /// 決まった出力を返し、呼ばれた操作を覚える git。`bases` にある ref だけが見つかる。
    #[derive(Default)]
    struct FakeGit {
        calls: Mutex<Vec<String>>,
        bases: Vec<(&'static str, &'static str)>,
        untracked: Vec<String>,
        /// status に衝突したファイル（c.ts。あちらでは消えた）を足す
        conflicted: bool,
        op: Option<Operation>,
        /// staged_raw が順に返す中身（空になったら決まった中身）。読んでいる間にステージされたことを模す
        staged_seq: Mutex<Vec<&'static [u8]>>,
    }

    impl ScmGit for FakeGit {
        fn branch(&self, _: &Path) -> Result<Option<String>, String> {
            Ok(Some("asterism/fix".into()))
        }
        fn merge_base(&self, _: &Path, base: &str) -> Result<Option<String>, String> {
            Ok(self.bases.iter().find(|(b, _)| *b == base).map(|(_, c)| c.to_string()))
        }
        fn name_status(&self, _: &Path, from: &str) -> Result<Vec<u8>, String> {
            self.calls.lock().unwrap().push(format!("name-status {from}"));
            Ok(b"M\0a.ts\0".to_vec())
        }
        fn untracked(&self, _: &Path) -> Result<Vec<String>, String> {
            Ok(self.untracked.clone())
        }
        fn files(&self, _: &Path) -> Result<Vec<String>, String> {
            Ok(self.untracked.clone())
        }
        fn file_diff(
            &self,
            _: &Path,
            from: &str,
            file: &str,
            untracked: bool,
            o: &DiffOptions,
        ) -> Result<String, String> {
            self.calls.lock().unwrap().push(format!(
                "diff {from} {file} {untracked} {:?} {} {:?}",
                o.context, o.ignore_whitespace, o.old_file
            ));
            Ok("@@ -1 +1 @@\n-a\n+b\n".into())
        }
        fn grep(&self, _: &Path, query: &str) -> Result<(Vec<u8>, bool), String> {
            self.calls.lock().unwrap().push(format!("grep {query}"));
            Ok((b"a.ts\x001\x00hit\nb.ts\x002\x00hit\n".to_vec(), query == "huge"))
        }
        fn status(&self, _: &Path) -> Result<Vec<u8>, String> {
            Ok(if self.conflicted { b"M  a.ts\0UD c.ts\0".to_vec() } else { b"M  a.ts\0".to_vec() })
        }
        fn staged_raw(&self, _: &Path) -> Result<Vec<u8>, String> {
            let mut seq = self.staged_seq.lock().unwrap();
            if !seq.is_empty() {
                return Ok(seq.remove(0).to_vec());
            }
            Ok(b":100644 100644 1111 2222 M\0a.ts\0".to_vec())
        }
        fn log(&self, _: &Path, from: Option<&str>) -> Result<Vec<Commit>, String> {
            self.calls.lock().unwrap().push(format!("log {from:?}"));
            Ok(vec![])
        }
        fn ahead_behind(&self, _: &Path, base: &str) -> Result<(usize, usize), String> {
            self.calls.lock().unwrap().push(format!("ahead-behind {base}"));
            Ok((2, 1))
        }
        fn commit(&self, _: &Path, message: &str, all: bool, amend: bool) -> Result<String, String> {
            self.calls.lock().unwrap().push(format!("commit {message} {all} {amend}"));
            Ok("abc123".into())
        }
        fn stage(&self, _: &Path, files: &[String], stage: bool) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("stage {files:?} {stage}"));
            Ok(())
        }
        fn push(&self, _: &Path, remote: &str) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("push {remote}"));
            Ok(())
        }
        fn operation(&self, _: &Path) -> Result<Option<Operation>, String> {
            Ok(self.op)
        }
        fn operation_target(&self, _: &Path, _: Operation) -> Result<String, String> {
            Ok("abc123".into())
        }
        fn unmerged(&self, _: &Path) -> Result<Vec<u8>, String> {
            Ok(if self.conflicted { b"100644 abc 2\tc.ts\0".to_vec() } else { Vec::new() })
        }
        fn take_side(&self, _: &Path, file: &str, side: Side) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("take {file} {side:?}"));
            Ok(())
        }
        fn finish(&self, _: &Path, op: Operation, abort: bool) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("finish {op:?} {abort}"));
            Ok(())
        }
        fn change_text(
            &self,
            _: &Path,
            from: &str,
            cached: bool,
            exclude: &[String],
            _: usize,
        ) -> Result<(String, bool), String> {
            let extra = exclude.iter().filter(|e| !e.starts_with("**/")).cloned().collect::<Vec<_>>();
            self.calls.lock().unwrap().push(format!("change-text {from} {cached} {extra:?}"));
            assert!(exclude.contains(&"**/.env".to_string()), "秘密を含みやすいファイルはいつも除く");
            Ok((" a.ts | 1 +\n\ndiff --git a/a.ts b/a.ts\n+x\n".into(), false))
        }
    }

    /// 渡された文を覚え、決まった出力を返すコマンド
    struct FakeRunner(Mutex<String>, &'static str);

    impl crate::commit_message::CommandRunner for FakeRunner {
        fn run(
            &self,
            _: &Path,
            command: &str,
            input: &str,
            _: std::time::Duration,
            _: usize,
        ) -> Result<String, String> {
            *self.0.lock().unwrap() = format!("{command}\n{input}");
            Ok(self.1.into())
        }
    }

    #[test]
    fn commit_message_passes_the_staged_diff_to_the_command_and_cleans_its_output() {
        let g = FakeGit { bases: vec![("HEAD", "h1")], ..Default::default() };
        let r = FakeRunner(Mutex::default(), "```\nfix: a\n```\n");
        let args = json!({ "path": "/w", "command": "claude -p", "exclude": ["secret/**"] });
        let out = crate::commit_message::run(&g, &r, args).unwrap();
        assert_eq!(out, json!({ "message": "fix: a", "staged": true, "truncated": false }));
        assert_eq!(calls(&g), ["change-text h1 true [\"secret/**\"]", "log None"], "ステージ済みがあればそれだけ");
        let input = r.0.lock().unwrap().clone();
        assert!(input.starts_with("claude -p\n次の変更のコミットメッセージ"), "{input}");
        assert!(input.ends_with("diff --git a/a.ts b/a.ts\n+x\n"));
        let empty = FakeRunner(Mutex::default(), "  \n");
        assert!(crate::commit_message::run(&g, &empty, json!({ "path": "/w", "command": "x" })).is_err());
        assert!(crate::commit_message::run(&g, &r, json!({ "path": "/w", "command": " " })).is_err());
    }

    #[test]
    fn conflicts_show_in_the_status_and_resolve_only_conflicted_files() {
        let g = FakeGit { conflicted: true, op: Some(Operation::Rebase), ..Default::default() };
        let out = run(&g, "scm.status", json!({ "path": "/w" })).unwrap();
        assert_eq!(out["conflicts"], json!([{ "path": "c.ts", "ours": true, "theirs": false }]));
        assert_eq!(out["operation"], "rebase");
        assert_eq!(out["changes"], json!([{ "path": "a.ts", "kind": "M", "staged": true }]));
        calls(&g);
        let resolve = |file: &str, take: &str| {
            crate::conflicts::run(&g, "scm.resolve", json!({ "path": "/w", "file": file, "take": take }))
        };
        resolve("c.ts", "theirs").unwrap();
        resolve("c.ts", "mark").unwrap();
        assert_eq!(
            resolve("a.ts", "ours").unwrap_err().code,
            ErrorCode::InvalidArgs,
            "衝突していないファイルは上書きしない"
        );
        assert!(resolve("../c.ts", "ours").is_err());
        assert!(resolve("c.ts", "both").is_err());
        crate::conflicts::run(&g, "scm.continue", json!({ "path": "/w" })).unwrap();
        let id = operation_id(&g, Path::new("/w")).unwrap().unwrap();
        crate::conflicts::run(&g, "scm.abort", json!({ "path": "/w", "operationId": id })).unwrap();
        // 確認を出したあとに、ターミナルで中止して別の操作を始めていた
        let stale = crate::conflicts::run(&g, "scm.abort", json!({ "path": "/w", "operationId": "0000" }));
        assert_eq!(stale.unwrap_err().code, ErrorCode::Failed);
        assert_eq!(
            calls(&g),
            ["take c.ts Theirs", "stage [\"c.ts\"] true", "finish Rebase false", "finish Rebase true"]
        );
        let err = run(&g, "scm.commit", json!({ "path": "/w", "message": "x" })).unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidArgs, "衝突が残っている間は全部コミットしない");
        run(&g, "scm.commit", json!({ "path": "/w", "message": "x", "all": false })).unwrap();
        let none = FakeGit::default();
        assert!(crate::conflicts::run(&none, "scm.abort", json!({ "path": "/w" })).is_err(), "途中の操作が無い");
    }

    fn calls(g: &FakeGit) -> Vec<String> {
        std::mem::take(&mut *g.calls.lock().unwrap())
    }

    #[test]
    fn search_returns_matches_and_says_when_it_stopped_early() {
        let g = FakeGit::default();
        let got = run(&g, "scm.search", json!({ "path": "/w", "query": "hit", "limit": 1 })).unwrap();
        assert_eq!(got, json!({ "matches": [{ "path": "a.ts", "line": 1, "text": "hit" }], "truncated": true }));
        assert_eq!(calls(&g), ["grep hit"]);
        let capped = run(&g, "scm.search", json!({ "path": "/w", "query": "huge" })).unwrap();
        assert_eq!(
            capped["truncated"], true,
            "出力が大きすぎて読むのをやめたら、件数が上限に届かなくても打ち切りと言う"
        );
        assert!(run(&g, "scm.search", json!({ "path": "/w", "query": " " })).is_err());
    }

    #[test]
    fn the_base_is_the_fork_point_then_head_then_the_empty_tree() {
        let g = FakeGit { bases: vec![("origin/main", "fork"), ("HEAD", "head")], ..Default::default() };
        run(&g, "scm.changes", json!({ "path": "/w", "base": "origin/main" })).unwrap();
        run(&g, "scm.changes", json!({ "path": "/w", "base": "gone" })).unwrap();
        run(&g, "scm.changes", json!({ "path": "/w" })).unwrap();
        assert_eq!(calls(&g), ["name-status fork", "name-status head", "name-status head"]);
        let orphan = FakeGit::default();
        run(&orphan, "scm.changes", json!({ "path": "/w" })).unwrap();
        assert_eq!(calls(&orphan), [format!("name-status {EMPTY_TREE}")]);
    }

    #[test]
    fn changes_add_untracked_files_once() {
        let g = FakeGit { untracked: vec!["new.ts".into(), "a.ts".into()], ..Default::default() };
        let out = run(&g, "scm.changes", json!({ "path": "/w" })).unwrap();
        assert_eq!(out, json!([{ "path": "a.ts", "kind": "M" }, { "path": "new.ts", "kind": "?" }]));
    }

    #[test]
    fn files_are_sorted_once_and_need_an_absolute_path() {
        let g = FakeGit { untracked: vec!["b.ts".into(), "a.ts".into(), "b.ts".into()], ..Default::default() };
        assert_eq!(run(&g, "scm.files", json!({ "path": "/w" })).unwrap(), json!(["a.ts", "b.ts"]));
        assert!(run(&g, "scm.files", json!({ "path": "w" })).is_err());
    }

    #[test]
    fn diff_checks_the_file_stays_inside_the_tree() {
        let g = FakeGit::default();
        let out = run(&g, "scm.diff", json!({ "path": "/w", "file": "src/a.ts", "untracked": true })).unwrap();
        assert_eq!(out["hunks"][0]["lines"][1], json!({ "type": "add", "text": "b" }));
        assert_eq!(calls(&g), [format!("diff {EMPTY_TREE} src/a.ts true None false None")]);
        assert_eq!(out["from"], Value::Null, "空のツリーと比べたときは null");
        let head = FakeGit { bases: vec![("HEAD", "h1")], ..Default::default() };
        let out = run(&head, "scm.diff", json!({ "path": "/w", "file": "a", "context": 1, "ignoreWhitespace": true }))
            .unwrap();
        assert_eq!(out["from"], "h1");
        assert_eq!(calls(&head), ["diff h1 a false Some(1) true None"], "設定の行数と空白の無視を git に渡す");
        for bad in ["../x", "/etc/passwd", "-", "a/../../b", ""] {
            let err = run(&g, "scm.diff", json!({ "path": "/w", "file": bad })).unwrap_err();
            assert_eq!(err.code, ErrorCode::InvalidArgs, "{bad}");
        }
        assert!(run(&g, "scm.diff", json!({ "path": "rel", "file": "a" })).is_err());
    }

    #[test]
    fn status_counts_against_the_base_only_when_it_exists() {
        let g = FakeGit { bases: vec![("origin/main", "fork")], ..Default::default() };
        let out = run(&g, "scm.status", json!({ "path": "/w", "base": "origin/main" })).unwrap();
        assert_eq!(
            (out["ahead"].clone(), out["behind"].clone(), out["base"].clone()),
            (json!(2), json!(1), json!("origin/main"))
        );
        assert_eq!(out["changes"], json!([{ "path": "a.ts", "kind": "M", "staged": true }]));
        assert_eq!(calls(&g), ["ahead-behind origin/main", "log Some(\"fork\")"]);
        let out = run(&g, "scm.status", json!({ "path": "/w", "base": "gone" })).unwrap();
        assert_eq!((out["ahead"].clone(), out["base"].clone()), (json!(0), Value::Null));
        assert_eq!(calls(&g), ["log None"], "コミットが無い・ベースが無いときは HEAD までの全部");
    }

    #[test]
    fn commit_needs_a_message_and_push_a_plain_remote_name() {
        let g = FakeGit::default();
        assert_eq!(
            run(&g, "scm.commit", json!({ "path": "/w", "message": "fix" })).unwrap(),
            json!({ "hash": "abc123" })
        );
        assert_eq!(
            run(&g, "scm.commit", json!({ "path": "/w", "message": " " })).unwrap_err().code,
            ErrorCode::InvalidArgs
        );
        run(&g, "scm.push", json!({ "path": "/w" })).unwrap();
        run(&g, "scm.push", json!({ "path": "/w", "branch": "asterism/fix" })).unwrap();
        // ターミナルで別のブランチに移ったあとの、古い表示からの push
        assert_eq!(run(&g, "scm.push", json!({ "path": "/w", "branch": "main" })).unwrap_err().code, ErrorCode::Failed);
        assert_eq!(
            run(&g, "scm.push", json!({ "path": "/w", "remote": "--force" })).unwrap_err().code,
            ErrorCode::InvalidArgs
        );
        run(&g, "scm.commit", json!({ "path": "/w", "message": "", "all": false, "amend": true })).unwrap();
        run(&g, "scm.stage", json!({ "path": "/w", "files": ["a.rs", "-n"] })).unwrap();
        run(&g, "scm.unstage", json!({ "path": "/w", "files": ["a.rs"] })).unwrap();
        // 空の一覧は git を呼ばない（呼ぶと全部が対象になる）
        run(&g, "scm.stage", json!({ "path": "/w", "files": [] })).unwrap();
        run(&g, "scm.unstage", json!({ "path": "/w", "files": [] })).unwrap();
        for bad in ["/etc/passwd", "../x", ""] {
            assert!(run(&g, "scm.stage", json!({ "path": "/w", "files": [bad] })).is_err(), "{bad}");
        }
        assert_eq!(
            calls(&g),
            [
                "commit fix true false",
                "push origin",
                "push origin",
                "commit  false true",
                "stage [\"a.rs\", \"-n\"] true",
                "stage [\"a.rs\"] false"
            ]
        );
    }

    #[test]
    fn commit_refuses_when_the_staged_files_differ_from_what_the_caller_saw() {
        let g = FakeGit::default();
        let err = run(&g, "scm.commit", json!({ "path": "/w", "message": "x", "stagedId": "old" })).unwrap_err();
        assert_eq!(err.code, ErrorCode::Failed);
        assert!(calls(&g).is_empty(), "コミットしない");
        let id = run(&g, "scm.status", json!({ "path": "/w" })).unwrap()["stagedId"].clone();
        calls(&g);
        run(&g, "scm.commit", json!({ "path": "/w", "message": "x", "all": false, "stagedId": id })).unwrap();
        assert_eq!(calls(&g), ["commit x false false"]);
    }

    #[test]
    fn status_rereads_when_the_stage_changes_while_reading_and_the_id_depends_on_the_place() {
        // 1 回目は読む前が空・後が a.ts（読んでいる間に git add）→ 読み直し、2 回目は前後とも a.ts
        let g = FakeGit { staged_seq: Mutex::new(vec![b"", b"x", b"x", b"x"]), ..Default::default() };
        let id = run(&g, "scm.status", json!({ "path": "/w" })).unwrap()["stagedId"].clone();
        assert_eq!(calls(&g).iter().filter(|c| c.starts_with("log")).count(), 2, "コミットの一覧も読み直す");
        let steady = FakeGit { staged_seq: Mutex::new(vec![b"x", b"x", b"x"]), ..Default::default() };
        assert_eq!(id, run(&steady, "scm.status", json!({ "path": "/w" })).unwrap()["stagedId"], "後の印を付ける");
        // 変わり続けるなら断る
        let busy =
            FakeGit { staged_seq: Mutex::new(vec![b"1", b"2", b"3", b"4", b"5", b"6", b"7"]), ..Default::default() };
        assert_eq!(run(&busy, "scm.status", json!({ "path": "/w" })).unwrap_err().code, ErrorCode::Failed);
        // 同じ HEAD・同じステージでも、別の場所の印では断る
        let g = FakeGit::default();
        let other = run(&g, "scm.status", json!({ "path": "/other" })).unwrap()["stagedId"].clone();
        let err = run(&g, "scm.commit", json!({ "path": "/w", "message": "x", "stagedId": other })).unwrap_err();
        assert_eq!(err.code, ErrorCode::Failed);
    }

    #[test]
    fn every_spec_is_runnable_and_namespaced() {
        let g = FakeGit::default();
        for s in specs() {
            assert!(s.id.starts_with("scm."));
            let err = run(&g, &s.id, json!({ "nope": 1 })).unwrap_err();
            assert_eq!(err.code, ErrorCode::InvalidArgs, "{}", s.id);
        }
    }
}
