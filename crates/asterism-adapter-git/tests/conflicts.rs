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

#[test]
fn a_stale_confirmation_does_not_abort_or_overwrite_a_different_operation() {
    let t = tempfile::tempdir().unwrap();
    let wt = diverged(t.path());
    let path = wt.to_str().unwrap();
    // 最初のコミットから分けて a.txt を別に書き換えたブランチ（topic とも衝突する）
    let other = t.path().join("other");
    sh(&t.path().join("repo"), &["worktree", "add", "-q", "-b", "other", other.to_str().unwrap(), "main~1"]).unwrap();
    fs::write(other.join("a.txt"), "other side\n").unwrap();
    sh(&other, &["commit", "-q", "-am", "other"]).unwrap();
    let id = || scm("scm.status", json!({ "path": path })).unwrap()["operationId"].clone();

    assert!(sh(&wt, &["merge", "-q", "main"]).is_err());
    let first = id();
    assert!(first.is_string());
    assert_eq!(id(), first, "読み直しても同じ（確認が閉じ続けない）");

    // 確認を出したまま、ターミナルで中止して別のブランチをマージした（同じ種類の別の操作）
    sh(&wt, &["merge", "--abort"]).unwrap();
    assert!(sh(&wt, &["merge", "-q", "other"]).is_err());
    assert_ne!(id(), first);
    assert!(scm("scm.abort", json!({ "path": path, "operationId": first })).is_err(), "別のマージを中止しない");
    assert!(
        scm("scm.resolve", json!({ "path": path, "file": "a.txt", "take": "ours", "operationId": first })).is_err()
    );
    assert!(fs::read_to_string(wt.join("a.txt")).unwrap().contains("<<<<<<<"), "上書きしない");

    // 中止して、同じファイルが衝突する rebase を始めた（種類の違う操作。ours の意味が変わる）
    sh(&wt, &["merge", "--abort"]).unwrap();
    assert!(sh(&wt, &["rebase", "-q", "main"]).is_err());
    assert!(
        scm("scm.resolve", json!({ "path": path, "file": "a.txt", "take": "ours", "operationId": first })).is_err()
    );
    let now = id();
    scm("scm.abort", json!({ "path": path, "operationId": now })).unwrap();
    assert_eq!(scm("scm.status", json!({ "path": path })).unwrap()["operationId"], Value::Null);

    // 同じものを、別のコミットの上でマージし直した（別のブランチに切り替えて同じ main をマージしたのと同じ。対象も競合も同じで HEAD だけ違う）
    assert!(sh(&wt, &["merge", "-q", "main"]).is_err());
    let before = id();
    sh(&wt, &["merge", "--abort"]).unwrap();
    sh(&wt, &["commit", "-q", "--allow-empty", "-m", "another"]).unwrap();
    assert!(sh(&wt, &["merge", "-q", "main"]).is_err());
    assert!(
        scm("scm.abort", json!({ "path": path, "operationId": before })).is_err(),
        "別のコミットの上のマージを中止しない"
    );
    sh(&wt, &["merge", "--abort"]).unwrap();
}

#[test]
fn a_rebase_restarted_from_another_branch_at_the_same_commit_has_another_id() {
    let t = tempfile::tempdir().unwrap();
    let wt = diverged(t.path());
    let path = wt.to_str().unwrap();
    sh(&wt, &["branch", "twin"]).unwrap();
    assert!(sh(&wt, &["rebase", "-q", "main"]).is_err());
    let first = scm("scm.status", json!({ "path": path })).unwrap()["operationId"].clone();
    // 確認を出したまま、ターミナルで中止して、同じコミットを指す別のブランチで同じ rebase を始めた
    sh(&wt, &["rebase", "--abort"]).unwrap();
    sh(&wt, &["switch", "-q", "twin"]).unwrap();
    assert!(sh(&wt, &["rebase", "-q", "main"]).is_err());
    assert!(
        scm("scm.abort", json!({ "path": path, "operationId": first })).is_err(),
        "別のブランチの rebase を中止しない"
    );
    sh(&wt, &["rebase", "--abort"]).unwrap();
}

#[test]
fn a_stash_conflict_without_an_operation_still_has_an_id() {
    let t = tempfile::tempdir().unwrap();
    let wt = diverged(t.path());
    let path = wt.to_str().unwrap();
    fs::write(wt.join("a.txt"), "stashed\n").unwrap();
    sh(&wt, &["stash", "-q"]).unwrap();
    fs::write(wt.join("a.txt"), "committed\n").unwrap();
    sh(&wt, &["commit", "-q", "-am", "next"]).unwrap();
    assert!(sh(&wt, &["stash", "apply", "-q"]).is_err(), "取り出しで衝突する");
    let s = scm("scm.status", json!({ "path": path })).unwrap();
    assert_eq!(s["operation"], Value::Null);
    let first = s["operationId"].clone();
    assert!(first.is_string(), "途中の操作が無くても、競合があれば印がある");
    // 確認を出したまま、ターミナルで競合を片付けてマージを始め、同じファイルがまた競合した
    sh(&wt, &["checkout", "-q", "HEAD", "--", "a.txt"]).unwrap();
    assert!(sh(&wt, &["merge", "-q", "main"]).is_err());
    assert!(
        scm("scm.resolve", json!({ "path": path, "file": "a.txt", "take": "theirs", "operationId": first })).is_err()
    );
    assert!(fs::read_to_string(wt.join("a.txt")).unwrap().contains("<<<<<<<"), "上書きしない");
}
