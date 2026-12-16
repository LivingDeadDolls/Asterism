//! 偽の gh（`fake-gh`）で、gh の adapter の引数と出力の読み取りを確かめる。本物の gh・GitHub には触らない。

use std::{fs, path::Path};

use asterism_adapter_gh::GhCli;
use asterism_forge::{commands::run, forge::Forge};
use serde_json::json;

fn fake(dir: &Path) -> GhCli {
    let envs = vec![
        ("FAKE_GH_LOG".into(), dir.join("log").into_os_string()),
        ("FAKE_GH_STATE".into(), dir.join("pr").into_os_string()),
    ];
    GhCli::with_program(env!("CARGO_BIN_EXE_fake-gh"), envs)
}

/// `.git` のある一時フォルダ（偽の gh なので、中身の無い `.git` で足りる）。
fn repo() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join(".git")).unwrap();
    t
}

fn log(dir: &Path) -> Vec<String> {
    fs::read_to_string(dir.join("log")).unwrap_or_default().lines().map(String::from).collect()
}

#[test]
fn no_pr_then_create_then_the_status_reads_it_back() {
    let t = repo();
    let gh = fake(t.path());
    let path = t.path().to_str().unwrap();
    assert_eq!(run(&gh, "forge.prStatus", json!({ "path": path })).unwrap(), json!(null), "PR が無いのは誤りではない");
    let pr = run(
        &gh,
        "forge.prCreate",
        json!({ "path": path, "title": "Fix login", "body": "直した", "base": "main", "draft": true }),
    )
    .unwrap();
    assert_eq!(pr, json!({ "number": 12, "url": "https://example.invalid/owner/repo/pull/12", "state": "draft" }));
    assert_eq!(
        log(t.path()),
        [
            "pr view --json number,url,state,isDraft",
            "pr create --title Fix login --body 直した --base main --draft",
            "pr view --json number,url,state,isDraft",
        ]
    );
}

#[test]
fn issues_read_labels_and_authors() {
    let t = repo();
    let issues = fake(t.path()).issues(t.path(), 20).unwrap();
    assert_eq!(issues.len(), 2);
    assert_eq!(
        (issues[0].number, issues[0].labels.clone(), issues[0].author.as_str()),
        (3, vec!["bug".to_string()], "alice")
    );
    assert_eq!(issues[1].author, "", "退会した人の Issue は author が null");
    assert_eq!(log(t.path()), ["issue list --state open --limit 20 --json number,title,labels,author"]);
}

#[test]
fn failures_carry_the_reason_and_a_missing_gh_says_how_to_fix_it() {
    let t = repo();
    let missing = GhCli::with_program(t.path().join("no-such-gh"), vec![]);
    let err = missing.issues(t.path(), 1).unwrap_err();
    assert!(err.contains("gh auth login"), "{err}");
    let err = fake(t.path()).pr_for_branch(&t.path().join("nope")).unwrap_err();
    assert!(err.contains("フォルダではありません"), "{err}");
}

#[test]
fn a_folder_that_is_not_the_top_of_a_repository_is_refused_before_gh_runs() {
    let t = repo();
    let sub = t.path().join("not-a-repo");
    fs::create_dir(&sub).unwrap();
    let err = fake(t.path()).issues(&sub, 1).unwrap_err();
    assert!(err.contains("一番上"), "{err}");
    assert!(log(t.path()).is_empty(), "gh を呼ばない（親のリポジトリへ遡らせない）");
}

#[test]
fn auth_status_reads_the_version_and_accounts_and_a_missing_gh_is_not_an_error() {
    let t = tempfile::tempdir().unwrap();
    let got = run(&fake(t.path()), "forge.authStatus", json!({})).unwrap();
    assert_eq!(got["installed"], json!(true));
    assert_eq!(got["version"], json!("gh version 2.0.0 (fake)"));
    assert_eq!(
        got["accounts"],
        json!([{ "host": "github.com", "login": "octocat", "active": true, "state": "success", "scopes": "repo, read:org", "gitProtocol": "https", "tokenSource": "keyring" }])
    );
    let missing = GhCli::with_program(t.path().join("no-such-gh"), vec![]);
    assert_eq!(
        run(&missing, "forge.authStatus", json!({})).unwrap(),
        json!({ "installed": false, "path": null, "version": null, "accounts": [] })
    );
}
