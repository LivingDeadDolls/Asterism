//! 本物の git（一時フォルダのリポジトリ）で、対応済みにしたときのワークツリーの片付けを通す:
//! worktree.create → worktree.attach → task.markDone（cleanup）→ TaskMarkedDone の受け手が消す。作成の守り（場所の外・既存のブランチ）も通す。

use std::{fs, path::Path, process::Command};

use asterism_core::core::Core;
use serde_json::{Value, json};

/// テストの中で使う git（利用者の設定を読まない）。
fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.invalid"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn setup(t: &Path) -> (String, String) {
    let root = t.join("repo");
    fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    fs::write(root.join("README.md"), "hi\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "first"]);
    (root.to_string_lossy().into_owned(), t.join("wts/fix").to_string_lossy().into_owned())
}

fn create_and_attach(core: &Core, root: &str, path: &str) {
    core.run("project.seed", json!({ "projects": [{ "name": "web", "root": root }] })).unwrap();
    core.run("task.add", json!({ "project": "web", "title": "Fix", "slug": "fix" })).unwrap();
    core.run("worktree.create", json!({ "repoRoot": root, "path": path, "branch": "asterism/fix" })).unwrap();
    core.run("worktree.attach", json!({ "task": "web/fix", "repoRoot": root, "path": path, "branch": "asterism/fix" }))
        .unwrap();
}

fn branch_exists(root: &str) -> bool {
    let out = Command::new("git").args(["-C", root, "branch", "--list", "asterism/fix"]).output().unwrap();
    !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

/// CLI の `run worktree.create` も同じ道（Core::run）を通る
#[test]
fn creating_refuses_a_path_outside_and_an_existing_branch_in_japanese() {
    let t = tempfile::tempdir().unwrap();
    let (root, path) = setup(t.path());
    let core = Core::open(&t.path().join("state.db")).unwrap();
    let create = |path: &str, branch: &str| {
        core.run("worktree.create", json!({ "repoRoot": root, "path": path, "branch": branch })).unwrap_err().message
    };
    let outside = t.path().join("wts/../x").to_string_lossy().into_owned();
    assert!(create(&outside, "asterism/x").contains(".. は使えません"), "{}", create(&outside, "asterism/x"));
    assert!(!t.path().join("x").exists(), "場所の外に作らない");
    let taken = create(&path, "main");
    assert_eq!(taken, "ブランチ main はすでに存在します");
    assert!(!Path::new(&path).exists());
}

#[test]
fn marking_done_with_cleanup_removes_the_worktree_and_branch() {
    let t = tempfile::tempdir().unwrap();
    let (root, path) = setup(t.path());
    let core = Core::open(&t.path().join("state.db")).unwrap();
    create_and_attach(&core, &root, &path);
    assert!(Path::new(&path).exists() && branch_exists(&root));

    let out = core.run("task.markDone", json!({ "task": "web/fix", "cleanup": "worktreeAndBranch" })).unwrap();
    assert_eq!(out, Value::Null, "失敗が無ければ戻り値は今までどおり");
    assert!(!Path::new(&path).exists(), "ワークツリーが消えた");
    assert!(!branch_exists(&root), "ブランチが消えた");
}

#[test]
fn records_survive_a_restart_and_a_dirty_worktree_is_kept_with_the_reason_returned() {
    let t = tempfile::tempdir().unwrap();
    let (root, path) = setup(t.path());
    let db = t.path().join("state.db");
    create_and_attach(&Core::open(&db).unwrap(), &root, &path);
    fs::write(Path::new(&path).join("wip.txt"), "wip\n").unwrap();

    let core = Core::open(&db).unwrap(); // 起動し直しても、タスクとワークツリーの対応は残る
    assert_eq!(core.run("worktree.get", json!({ "task": "web/fix" })).unwrap()["path"], path);
    let out = core.run("task.markDone", json!({ "task": "web/fix", "cleanup": "worktree" })).unwrap();
    let errors = out["receiverErrors"].as_array().unwrap();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].as_str().unwrap().contains("web/fix のワークツリーをクリーンアップできません"), "{errors:?}");
    assert!(Path::new(&path).join("wip.txt").exists(), "コミットしていない変更のあるワークツリーは消さない");
    let list = core.run("task.list", json!({})).unwrap();
    assert_eq!(list[0]["done"], true, "対応済みにはなる");
}
