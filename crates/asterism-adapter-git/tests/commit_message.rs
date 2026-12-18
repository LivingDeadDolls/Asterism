//! 一時フォルダの本物の git で、コミットのメッセージを作るときに渡す差分（`scm.commitMessage`）を確かめる。
//! コマンドは `cat`（渡された文をそのまま返す）にして、何が渡ったかを見る。

use std::{fs, path::Path};

use asterism_adapter_git::{cli::GitCli, shell::Shell};
use serde_json::json;

fn sh(dir: &Path, args: &[&str]) {
    GitCli::isolated().run(dir, args).unwrap_or_else(|e| panic!("git {args:?}: {e}"));
}

fn passed(dir: &Path, exclude: &[&str]) -> String {
    let args = json!({ "path": dir.to_str().unwrap(), "command": "cat", "exclude": exclude });
    let out = asterism_scm::commit_message::run(&GitCli::isolated(), &Shell::default(), args)
        .unwrap_or_else(|e| panic!("{}", e.message));
    out["message"].as_str().unwrap().to_string()
}

#[test]
fn staged_changes_are_passed_alone_and_secret_files_never() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path();
    sh(dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("a.txt"), "one\n").unwrap();
    sh(dir, &["add", "."]);
    sh(dir, &["commit", "-q", "-m", "最初のコミット"]);
    fs::write(dir.join("a.txt"), "one\nstaged line\n").unwrap();
    fs::write(dir.join(".env"), "TOKEN=do-not-send\n").unwrap();
    fs::create_dir(dir.join("private")).unwrap();
    fs::write(dir.join("private/x.txt"), "deny rule\n").unwrap();
    fs::write(dir.join("new.txt"), "untracked line\n").unwrap();
    sh(dir, &["add", "a.txt", ".env", "private/x.txt"]);
    fs::write(dir.join("a.txt"), "one\nstaged line\nunstaged line\n").unwrap();

    let p = passed(dir, &["private/**"]);
    assert!(p.contains("- 最初のコミット\n"), "最近のコミットを書き方の見本に渡す");
    assert!(p.contains("+staged line") && !p.contains("unstaged line"), "ステージ済みだけ: {p}");
    assert!(!p.contains("do-not-send") && !p.contains("deny rule"), "秘密のファイルと除くファイルは渡さない: {p}");
    assert!(!p.contains("untracked line"));

    // ステージ済みが無ければ全部（まだ追加していないファイルも）
    sh(dir, &["reset", "-q"]);
    let p = passed(dir, &["private/**"]);
    assert!(p.contains("+unstaged line") && p.contains("+untracked line"), "{p}");
    assert!(!p.contains("do-not-send") && !p.contains("deny rule"), "{p}");
}

#[test]
fn a_repository_without_commits_passes_everything_against_the_empty_tree() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path();
    sh(dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("first.txt"), "hello\n").unwrap();
    assert!(passed(dir, &[]).contains("+hello"));
    sh(dir, &["add", "."]);
    assert!(passed(dir, &[]).contains("+hello"), "ステージ済みも空のツリーと比べる");
}
