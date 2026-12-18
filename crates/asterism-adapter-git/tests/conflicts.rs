//! 一時フォルダの本物の git で、衝突の解決（`scm.resolve`・`scm.abort`・`scm.continue`）を確かめる。
//! merge・rebase はワークツリーの中で起こす（途中の操作の印がワークツリーごとの git のフォルダにあるため）。

use std::{fs, path::Path};

use asterism_adapter_git::cli::GitCli;
use serde_json::{Value, json};

fn sh(dir: &Path, args: &[&str]) -> Result<String, String> {
    GitCli::isolated().run(dir, args)
}

fn scm(id: &str, args: Value) -> Result<Value, String> {
    let git = GitCli::isolated();
    let run = if matches!(id, "scm.resolve" | "scm.abort" | "scm.continue") {
        asterism_scm::conflicts::run
    } else {
        asterism_scm::commands::run
    };
    run(&git, id, args).map_err(|e| e.message)
}

/// main と、ワークツリー（ブランチ topic）で同じ行を別々に書き換えたリポジトリ。`gone.txt` は topic で消し、main で書き換える
fn diverged(t: &Path) -> std::path::PathBuf {
    let (root, wt) = (t.join("repo"), t.join("wt"));
    fs::create_dir_all(&root).unwrap();
    sh(&root, &["init", "-q", "-b", "main"]).unwrap();
    fs::write(root.join("a.txt"), "base\n").unwrap();
    fs::write(root.join("gone.txt"), "keep\n").unwrap();
    sh(&root, &["add", "."]).unwrap();
    sh(&root, &["commit", "-q", "-m", "first"]).unwrap();
    sh(&root, &["worktree", "add", "-q", "-b", "topic", wt.to_str().unwrap(), "main"]).unwrap();
    fs::write(root.join("a.txt"), "main side\n").unwrap();
    fs::write(root.join("gone.txt"), "edited on main\n").unwrap();
    sh(&root, &["commit", "-q", "-am", "main"]).unwrap();
    fs::write(wt.join("a.txt"), "topic side\n").unwrap();
    sh(&wt, &["rm", "-q", "gone.txt"]).unwrap();
    sh(&wt, &["commit", "-q", "-am", "topic"]).unwrap();
    wt
}

#[test]
fn a_merge_conflict_is_listed_resolved_with_one_side_and_continued() {
    let t = tempfile::tempdir().unwrap();
    let wt = diverged(t.path());
    let path = wt.to_str().unwrap();
    assert!(sh(&wt, &["merge", "-q", "main"]).is_err(), "衝突で止まる");
    let s = scm("scm.status", json!({ "path": path })).unwrap();
    assert_eq!(s["operation"], "merge");
    assert_eq!(
        s["conflicts"],
        json!([{ "path": "a.txt", "ours": true, "theirs": true }, { "path": "gone.txt", "ours": false, "theirs": true }])
    );
    assert!(scm("scm.commit", json!({ "path": path, "message": "x" })).is_err(), "衝突の印ごと全部コミットしない");

    scm("scm.resolve", json!({ "path": path, "file": "a.txt", "take": "ours" })).unwrap();
    assert_eq!(fs::read_to_string(wt.join("a.txt")).unwrap(), "topic side\n");
    // こちらでは消したファイル: こちらを選ぶと消える
    scm("scm.resolve", json!({ "path": path, "file": "gone.txt", "take": "ours" })).unwrap();
    assert!(!wt.join("gone.txt").exists());
    let s = scm("scm.status", json!({ "path": path })).unwrap();
    assert_eq!(s["conflicts"], json!([]));
    scm("scm.continue", json!({ "path": path })).unwrap();
    let s = scm("scm.status", json!({ "path": path })).unwrap();
    assert_eq!(s["operation"], Value::Null, "エディタを開かずにマージのコミットを作る");
    assert_eq!(sh(&wt, &["rev-list", "--count", "--merges", "HEAD"]).unwrap(), "1");
}

#[test]
fn a_rebase_conflict_can_take_theirs_and_abort_puts_everything_back() {
    let t = tempfile::tempdir().unwrap();
    let wt = diverged(t.path());
    let path = wt.to_str().unwrap();
    let before = sh(&wt, &["rev-parse", "HEAD"]).unwrap();
    assert!(sh(&wt, &["rebase", "-q", "main"]).is_err());
    let s = scm("scm.status", json!({ "path": path })).unwrap();
    assert_eq!(s["operation"], "rebase");
    // rebase では theirs が自分のコミット（topic の側）
    scm("scm.resolve", json!({ "path": path, "file": "a.txt", "take": "theirs" })).unwrap();
    assert_eq!(fs::read_to_string(wt.join("a.txt")).unwrap(), "topic side\n");
    // 衝突していないファイルは断る
    assert!(scm("scm.resolve", json!({ "path": path, "file": "a.txt", "take": "ours" })).is_err());
    // 手で直したものを解決済みにする
    fs::write(wt.join("gone.txt"), "hand merged\n").unwrap();
    scm("scm.resolve", json!({ "path": path, "file": "gone.txt", "take": "mark" })).unwrap();
    assert_eq!(scm("scm.status", json!({ "path": path })).unwrap()["conflicts"], json!([]));

    scm("scm.abort", json!({ "path": path })).unwrap();
    assert_eq!(sh(&wt, &["rev-parse", "HEAD"]).unwrap(), before);
    assert_eq!(scm("scm.status", json!({ "path": path })).unwrap()["operation"], Value::Null);
    assert!(scm("scm.abort", json!({ "path": path })).is_err(), "途中の操作が無ければ断る");
}

#[test]
fn a_cherry_pick_conflict_is_named_and_aborted() {
    let t = tempfile::tempdir().unwrap();
    let wt = diverged(t.path());
    let path = wt.to_str().unwrap();
    assert!(sh(&wt, &["cherry-pick", "main"]).is_err());
    assert_eq!(scm("scm.status", json!({ "path": path })).unwrap()["operation"], "cherry-pick");
    scm("scm.abort", json!({ "path": path })).unwrap();
    assert_eq!(scm("scm.status", json!({ "path": path })).unwrap()["operation"], Value::Null);
}

#[test]
fn a_rebase_continues_without_an_editor_after_the_conflicts_are_resolved() {
    let t = tempfile::tempdir().unwrap();
    let wt = diverged(t.path());
    let path = wt.to_str().unwrap();
    assert!(sh(&wt, &["rebase", "-q", "main"]).is_err());
    scm("scm.resolve", json!({ "path": path, "file": "a.txt", "take": "theirs" })).unwrap();
    // 自分のコミット（theirs）では消したファイル: theirs を選ぶと消える
    scm("scm.resolve", json!({ "path": path, "file": "gone.txt", "take": "theirs" })).unwrap();
    assert!(!wt.join("gone.txt").exists());
    scm("scm.continue", json!({ "path": path })).unwrap();
    assert_eq!(scm("scm.status", json!({ "path": path })).unwrap()["operation"], Value::Null);
    assert_eq!(
        sh(&wt, &["rev-parse", "HEAD~1"]).unwrap(),
        sh(&wt, &["rev-parse", "main"]).unwrap(),
        "main の上に載せ直す"
    );
    assert_eq!(fs::read_to_string(wt.join("a.txt")).unwrap(), "topic side\n");
}
