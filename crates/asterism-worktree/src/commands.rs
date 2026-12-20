use std::path::{Path, PathBuf};

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::git::{Git, Setup};

/// `worktree.create` の引数。ワークツリーとブランチを作成し、セットアップ（worktree.setup）を実行します。パスはどれも絶対パスです。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateArgs {
    /// リポジトリの一番上のフォルダ
    repo_root: String,
    /// 作成するワークツリーのフォルダ（まだ無いこと）
    path: String,
    /// 作成するブランチ（まだ無いこと）
    branch: String,
    /// ベースブランチの ref（設定 `worktree.base_ref`）。無ければ今の HEAD、コミットが 1 つも無ければ空のブランチから作成します
    #[serde(default = "default_base")]
    base: String,
    /// 作成直後のセットアップ（設定 `worktree.setup`）
    #[serde(default)]
    setup: Setup,
}

fn default_base() -> String {
    "origin/HEAD".into()
}

/// `worktree.status` の引数。ワークツリーとブランチの、失われるかもしれない変更を数えます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StatusArgs {
    repo_root: String,
    /// ワークツリーのフォルダ（省略するとブランチだけを見ます）
    #[serde(default)]
    path: Option<String>,
    branch: String,
    /// 見ているタスクの ID。渡すと、その場所が別のタスクのワークツリーなら「無い」と返します（`taken` が true）
    #[serde(default)]
    #[allow(dead_code)] // 読むのは service（記録と照らす）
    task: Option<String>,
}

/// `worktree.remove` の引数。`git worktree remove` で削除します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RemoveArgs {
    repo_root: String,
    path: String,
    /// このタスクのブランチ。渡すと、その場所が別のブランチのワークツリー（同じ場所を使い直した別のタスク）なら削除しません
    #[serde(default)]
    branch: Option<String>,
    /// このタスクの ID。渡すと、その場所が別のタスクのワークツリーなら削除しません
    #[serde(default)]
    #[allow(dead_code)] // 読むのは service（記録と照らす）
    task: Option<String>,
    /// コミットしていない変更があっても削除する
    #[serde(default)]
    force: bool,
    /// サブモジュールにしか無いコミットがある（数えられない）ときも削除する（force とは別に、失われると知らせたときだけ渡す）
    #[serde(default)]
    drop_submodule_commits: bool,
}

/// `worktree.teardown` の引数。ワークツリーを削除する前のコマンド（worktree.teardown）を、ワークツリーの中で実行します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct TeardownArgs {
    repo_root: String,
    path: String,
    /// このタスクのブランチ。渡すと、その場所が別のブランチのワークツリーなら実行しません
    #[serde(default)]
    branch: Option<String>,
    /// このタスクの ID。渡すと、その場所が別のタスクのワークツリーなら実行しません
    #[serde(default)]
    #[allow(dead_code)] // 読むのは service（記録と照らす）
    task: Option<String>,
    /// ワークツリーの中で順に実行するコマンド（設定 `worktree.teardown.commands`）。失敗したらそこで停止します
    commands: Vec<String>,
}

/// `worktree.deleteBranch` の引数。`git branch -d` で削除します。このブランチにしかないコミットが無ければ `-D` で削除します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DeleteBranchArgs {
    repo_root: String,
    branch: String,
    /// このタスクの ID。渡すと、同じ名前のブランチを別のタスクが使っていれば削除しません
    #[serde(default)]
    #[allow(dead_code)] // 読むのは service（記録と照らす）
    task: Option<String>,
    /// マージしていなくても削除する（`git branch -D`）
    #[serde(default)]
    force: bool,
    /// このブランチにしかないコミットがあれば、force でも削除しない（設定 `worktree.block_if_unpushed`）
    #[serde(default = "yes")]
    block_if_unpushed: bool,
}

fn yes() -> bool {
    true
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

/// この crate のコマンド（画面と CLI が使う。パレットには出さない）。
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<CreateArgs>("worktree.create", "ワークツリーを作成"),
        spec::<StatusArgs>("worktree.status", "削除で失われる変更を確認"),
        spec::<RemoveArgs>("worktree.remove", "ワークツリーを削除"),
        spec::<TeardownArgs>("worktree.teardown", "削除前のコマンドを実行"),
        spec::<DeleteBranchArgs>("worktree.deleteBranch", "ローカルブランチを削除"),
        spec::<crate::service::AttachArgs>("worktree.attach", "ワークツリーを関連付ける"),
        spec::<crate::service::GetArgs>("worktree.get", "関連付けたワークツリー"),
    ]
}

pub fn run(git: &dyn Git, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "worktree.create" => {
            let a: CreateArgs = parse(args)?;
            let (root, path) = (absolute(&a.repo_root)?, absolute(&a.path)?);
            // ワークツリー名の `..` で、場所の外に作らない（作るときだけ断る。前の版で作ったものの状態・削除は断らない）
            if path.components().any(|c| c == std::path::Component::ParentDir) {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("ワークツリーの場所に .. は使えません: {}", a.path),
                ));
            }
            let branch = branch(&a.branch)?;
            let base = git.add_worktree(&root, &path, branch, &a.base).map_err(failed)?;
            let setup = git.setup(&root, &path, &a.setup);
            Ok(json!({ "base": base, "setup": setup }))
        }
        "worktree.status" => {
            let a: StatusArgs = parse(args)?;
            let path = a.path.as_deref().map(absolute).transpose()?;
            let status = git.status(&absolute(&a.repo_root)?, path.as_deref(), branch(&a.branch)?).map_err(failed)?;
            Ok(json!(status))
        }
        "worktree.remove" => {
            let a: RemoveArgs = parse(args)?;
            let (root, path) = (absolute(&a.repo_root)?, absolute(&a.path)?);
            ensure_own(git, &root, &path, a.branch.as_deref())?;
            git.remove_worktree(&root, &path, a.force, a.drop_submodule_commits).map_err(failed)?;
            Ok(Value::Null)
        }
        "worktree.teardown" => {
            let a: TeardownArgs = parse(args)?;
            let (root, path) = (absolute(&a.repo_root)?, absolute(&a.path)?);
            if !path.is_dir() {
                return Ok(json!(crate::git::SetupReport::default()));
            }
            ensure_own(git, &root, &path, a.branch.as_deref())?;
            // 準備（setup）と同じ流し方で、コマンドだけを流す
            let only = Setup { copy: vec![], symlink: vec![], commands: a.commands };
            Ok(json!(git.setup(&root, &path, &only)))
        }
        "worktree.deleteBranch" => {
            let a: DeleteBranchArgs = parse(args)?;
            let (root, branch) = (absolute(&a.repo_root)?, branch(&a.branch)?);
            let unpushed = git.status(&root, None, branch).map(|s| s.unpushed);
            if a.block_if_unpushed {
                let unpushed = unpushed.clone().map_err(failed)?;
                if unpushed > 0 {
                    return Err(failed(format!(
                        "{branch} にしかないコミットが {unpushed} 件あるため削除しません。push するか、設定の「未 push なら削除しない」をオフにしてください"
                    )));
                }
            }
            // このブランチにしかないコミットが無ければ、消しても失われないので -D で消す
            // （-d はマージ済みかで決めるので、push 済みでまだマージしていないブランチを消せない）
            git.delete_branch(&root, branch, a.force || unpushed == Ok(0)).map_err(failed)?;
            Ok(Value::Null)
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は asterism-worktree のコマンドではありません"))),
    }
}

/// その場所が、このタスク（`branch`）のワークツリーか。別のブランチのワークツリーなら断る（同じ場所を使い直した別のタスクのものを消さない）
fn ensure_own(git: &dyn Git, root: &Path, path: &Path, branch: Option<&str>) -> Result<(), CommandError> {
    let Some(b) = branch else { return Ok(()) };
    let status = git.status(root, Some(path), self::branch(b)?).map_err(failed)?;
    if path.exists() && !status.worktree_exists {
        return Err(failed(format!(
            "{} はこのタスク（ブランチ {b}）のワークツリーではないため、操作しません",
            path.display()
        )));
    }
    Ok(())
}

fn parse<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))
}

fn failed(message: impl Into<String>) -> CommandError {
    CommandError::new(ErrorCode::Failed, message)
}

/// 絶対パスだけを受け付ける（相対パスは、どこから見るかで別の場所になるため）。
fn absolute(s: &str) -> Result<PathBuf, CommandError> {
    let p = Path::new(s);
    if p.is_absolute() {
        Ok(p.to_path_buf())
    } else {
        Err(CommandError::new(ErrorCode::InvalidArgs, format!("絶対パスで指定してください: {s}")))
    }
}

/// ブランチ名の最低限の検査（`-` で始まると git のオプションになる）。細かい規則は git に任せる。
fn branch(s: &str) -> Result<&str, CommandError> {
    // git の ref の名前の決まり（git check-ref-format）のうち、省略表記（`@{-1}`・`@`）と範囲の記法を断るのに要るもの
    let bad = s.is_empty()
        || s.starts_with('-')
        || s == "@"
        || s.contains("@{")
        || s.contains("..")
        || s.ends_with('.')
        || s.ends_with('/')
        || s.ends_with(".lock")
        || s.split('/').any(|part| part.is_empty() || part.starts_with('.'))
        || s.chars().any(|c| c.is_whitespace() || c.is_control() || "~^:?*[\\".contains(c));
    if bad {
        Err(CommandError::new(ErrorCode::InvalidArgs, format!("ブランチ名にできません: {s:?}")))
    } else {
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn branch_names_reject_git_shorthands() {
        for bad in
            ["@{-1}", "@", "main@{1}", "a..b", "-d", "x y", "a/", "a.lock", ".hidden", "a//b", "a~1", "a^", "a:b"]
        {
            assert!(branch(bad).is_err(), "{bad}");
        }
        for ok in ["asterism/fix-login", "feature/日本語", "v1.2"] {
            assert!(branch(ok).is_ok(), "{ok}");
        }
    }
    use crate::git::{Base, SetupReport, WorktreeStatus};

    /// 呼ばれた操作を覚えるだけの git。
    #[derive(Default)]
    struct FakeGit {
        calls: Mutex<Vec<String>>,
        unpushed: usize,
    }

    impl Git for FakeGit {
        fn add_worktree(&self, _: &Path, path: &Path, branch: &str, base: &str) -> Result<Base, String> {
            self.calls.lock().unwrap().push(format!("add {} {branch} {base}", path.display()));
            Ok(Base::Head { commit: "c0ffee".into() })
        }
        fn status(&self, _: &Path, _: Option<&Path>, _: &str) -> Result<WorktreeStatus, String> {
            Ok(WorktreeStatus { unpushed: self.unpushed, ..Default::default() })
        }
        fn remove_worktree(&self, _: &Path, path: &Path, force: bool, _: bool) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("remove {} {force}", path.display()));
            Ok(())
        }
        fn delete_branch(&self, _: &Path, branch: &str, force: bool) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("branch -d {branch} {force}"));
            Ok(())
        }
        fn setup(&self, _: &Path, _: &Path, s: &Setup) -> SetupReport {
            self.calls.lock().unwrap().push(format!("setup {:?}", s.commands));
            SetupReport::default()
        }
        fn same_place(&self, a: &Path, b: &Path) -> bool {
            a == b
        }
        fn is_worktree_of(&self, _: &Path, _: &Path) -> bool {
            true
        }
    }

    #[test]
    fn teardown_runs_only_commands_and_skips_missing_worktrees() {
        let git = FakeGit::default();
        let dir = std::env::temp_dir();
        let args = |path: &str| json!({ "repoRoot": "/r", "path": path, "commands": ["make stop"] });
        run(&git, "worktree.teardown", args(dir.to_str().unwrap())).unwrap();
        run(&git, "worktree.teardown", args("/no/such/worktree")).unwrap();
        assert_eq!(*git.calls.lock().unwrap(), ["setup [\"make stop\"]"], "無いワークツリーでは流さない");
    }

    #[test]
    fn create_checks_args_then_adds_and_sets_up() {
        let git = FakeGit::default();
        let out = run(
            &git,
            "worktree.create",
            json!({ "repoRoot": "/r", "path": "/w/x", "branch": "asterism/x", "setup": { "commands": ["true"] } }),
        )
        .unwrap();
        assert_eq!(out["base"], json!({ "kind": "head", "commit": "c0ffee" }));
        assert_eq!(*git.calls.lock().unwrap(), ["add /w/x asterism/x origin/HEAD", "setup [\"true\"]"]);

        let bad = |args: Value| run(&git, "worktree.create", args).unwrap_err().code;
        assert_eq!(bad(json!({ "repoRoot": "r", "path": "/w/y", "branch": "b" })), ErrorCode::InvalidArgs, "相対パス");
        assert_eq!(
            bad(json!({ "repoRoot": "/r", "path": "/w/y", "branch": "-D" })),
            ErrorCode::InvalidArgs,
            "オプションになる名前"
        );
    }

    #[test]
    fn delete_branch_is_blocked_by_unpushed_commits_even_with_force() {
        let git = FakeGit { unpushed: 2, ..Default::default() };
        let err =
            run(&git, "worktree.deleteBranch", json!({ "repoRoot": "/r", "branch": "b", "force": true })).unwrap_err();
        assert!(err.message.contains("2 件"), "{}", err.message);
        assert!(git.calls.lock().unwrap().is_empty(), "止めたら git を呼ばない");

        run(
            &git,
            "worktree.deleteBranch",
            json!({ "repoRoot": "/r", "branch": "b", "force": true, "blockIfUnpushed": false }),
        )
        .unwrap();
        assert_eq!(*git.calls.lock().unwrap(), ["branch -d b true"]);
    }

    #[test]
    fn delete_branch_without_commits_only_on_it_does_not_wait_for_a_merge() {
        let args = json!({ "repoRoot": "/r", "branch": "b", "blockIfUnpushed": false });
        let pushed = FakeGit::default();
        run(&pushed, "worktree.deleteBranch", args.clone()).unwrap();
        assert_eq!(*pushed.calls.lock().unwrap(), ["branch -d b true"], "push 済みでマージ前でも消せる");
        let local = FakeGit { unpushed: 1, ..Default::default() };
        run(&local, "worktree.deleteBranch", args).unwrap();
        assert_eq!(
            *local.calls.lock().unwrap(),
            ["branch -d b false"],
            "失われるコミットがあれば git のマージの判定に任せる"
        );
    }
}
