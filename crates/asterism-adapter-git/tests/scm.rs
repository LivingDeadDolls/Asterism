//! 一時フォルダの本物の git リポジトリで、ソース管理のコマンド（asterism-scm）を確かめる。
//! git は利用者の設定を読まない形（`GitCli::isolated`）で呼ぶ。push 先は同じ一時フォルダの bare リポジトリ。

use std::{fs, path::Path};

use asterism_adapter_git::cli::GitCli;
use asterism_scm::commands::run;
use serde_json::{Value, json};

fn git() -> GitCli {
    GitCli::isolated()
}

fn sh(dir: &Path, args: &[&str]) -> String {
    git().run(dir, args).unwrap_or_else(|e| panic!("git {args:?}: {e}"))
}

fn scm(id: &str, args: Value) -> Value {
    run(&git(), id, args).unwrap_or_else(|e| panic!("{id}: {}", e.message))
}

fn kinds(changes: &Value) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = changes
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["path"].as_str().unwrap().to_string(), c["kind"].as_str().unwrap().to_string()))
        .collect();
    v.sort();
    v
}

/// main にコミットが 1 つあるリポジトリと、そこから分けたワークツリー（ブランチ asterism/fix）。
fn repo_and_worktree(t: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let (root, wt) = (t.join("repo"), t.join("wt"));
    fs::create_dir_all(&root).unwrap();
    sh(&root, &["init", "-q", "-b", "main"]);
    fs::write(root.join("a.txt"), "one\ntwo\nthree \n").unwrap();
    fs::write(root.join("old name.txt"), "rename me\n").unwrap();
    fs::write(root.join("gone.txt"), "bye\n").unwrap();
    sh(&root, &["add", "."]);
    sh(&root, &["commit", "-q", "-m", "first"]);
    sh(&root, &["worktree", "add", "-q", "-b", "asterism/fix", wt.to_str().unwrap(), "main"]);
    (root, wt)
}

#[test]
fn changes_against_the_base_include_commits_edits_renames_deletes_and_untracked_files() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = repo_and_worktree(t.path());
    // ブランチでのコミット 1 つ
    fs::write(wt.join("a.txt"), "one\nTWO\nthree \n").unwrap();
    sh(&wt, &["commit", "-q", "-am", "edit a"]);
    // まだコミットしていない変更
    sh(&wt, &["mv", "old name.txt", "new name.txt"]);
    fs::remove_file(wt.join("gone.txt")).unwrap();
    fs::write(wt.join("日本語 ファイル.md"), "# 見出し\n").unwrap();
    fs::write(wt.join("img.bin"), [0u8, 159, 146, 150, 0, 1]).unwrap();
    // main が先に進んでも、比べる先は分岐点
    fs::write(root.join("main-only.txt"), "x\n").unwrap();
    sh(&root, &["add", "."]);
    sh(&root, &["commit", "-q", "-m", "main moves on"]);

    let path = wt.to_str().unwrap();
    let changes = scm("scm.changes", json!({ "path": path, "base": "main" }));
    assert_eq!(
        kinds(&changes),
        [
            ("a.txt".into(), "M".into()),
            ("gone.txt".into(), "D".into()),
            ("img.bin".into(), "?".into()),
            ("new name.txt".into(), "R".into()),
            ("日本語 ファイル.md".into(), "?".into()),
        ]
    );
    let renamed = changes.as_array().unwrap().iter().find(|c| c["kind"] == "R").unwrap();
    assert_eq!(renamed["oldPath"], "old name.txt");

    // エクスプローラーの一覧: 今あるファイルだけ（消したもの・.gitignore のものは出さない）
    fs::write(wt.join(".gitignore"), "*.log\n").unwrap();
    fs::write(wt.join("debug.log"), "x\n").unwrap();
    assert_eq!(
        scm("scm.files", json!({ "path": path })),
        json!([".gitignore", "a.txt", "img.bin", "new name.txt", "日本語 ファイル.md"])
    );
    fs::remove_file(wt.join(".gitignore")).unwrap();
    fs::remove_file(wt.join("debug.log")).unwrap();

    let a = scm("scm.diff", json!({ "path": path, "base": "main", "file": "a.txt" }));
    let lines: Vec<(String, String)> = a["hunks"][0]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| (l["type"].as_str().unwrap().into(), l["text"].as_str().unwrap().into()))
        .collect();
    assert!(lines.contains(&("del".into(), "two".into())) && lines.contains(&("add".into(), "TWO".into())));
    assert!(lines.contains(&("ctx".into(), "three ".into())), "行末の空白を残す: {lines:?}");

    // 名前を変えたファイルは前の名前も渡すと、中身が同じなら差が出ない（新しい名前だけだと全行が足したことになる）
    let renamed =
        scm("scm.diff", json!({ "path": path, "base": "main", "file": "new name.txt", "oldFile": "old name.txt" }));
    assert_eq!(renamed["hunks"].as_array().map_or(0, Vec::len), 0, "{renamed}");
    let only_new = scm("scm.diff", json!({ "path": path, "base": "main", "file": "new name.txt" }));
    assert_eq!(only_new["hunks"][0]["lines"][0], json!({ "type": "add", "text": "rename me" }), "比べ方の確かめ");

    let new = scm("scm.diff", json!({ "path": path, "file": "日本語 ファイル.md", "untracked": true }));
    assert_eq!(new["hunks"][0]["lines"][0], json!({ "type": "add", "text": "# 見出し" }));
    let bin = scm("scm.diff", json!({ "path": path, "file": "img.bin", "untracked": true }));
    assert_eq!(bin["binary"], true);
    assert!(sh(&wt, &["status", "--porcelain"]).contains("?? img.bin"), "インデックスには足さない");

    let status = scm("scm.status", json!({ "path": path, "base": "main" }));
    assert_eq!(status["branch"], "asterism/fix");
    assert_eq!((status["ahead"].as_u64(), status["behind"].as_u64()), (Some(1), Some(1)));
    assert_eq!(status["commits"][0]["subject"], "edit a");
    let staged: Vec<&Value> = status["changes"].as_array().unwrap().iter().filter(|c| c["staged"] == true).collect();
    assert_eq!(staged.len(), 1, "git mv だけがステージ済み: {status}");
}

#[test]
fn a_branch_without_commits_is_compared_with_the_empty_tree() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("empty");
    fs::create_dir_all(&root).unwrap();
    sh(&root, &["init", "-q", "-b", "main"]);
    fs::write(root.join("staged.txt"), "s\n").unwrap();
    fs::write(root.join("loose.txt"), "l\n").unwrap();
    sh(&root, &["add", "staged.txt"]);
    let path = root.to_str().unwrap();
    let changes = scm("scm.changes", json!({ "path": path, "base": "origin/HEAD" }));
    assert_eq!(kinds(&changes), [("loose.txt".into(), "?".into()), ("staged.txt".into(), "A".into())]);
    let d = scm("scm.diff", json!({ "path": path, "file": "staged.txt" }));
    assert_eq!(d["hunks"][0]["lines"][0], json!({ "type": "add", "text": "s" }));
    let status = scm("scm.status", json!({ "path": path }));
    assert_eq!(
        (status["branch"].clone(), status["commits"].clone(), status["base"].clone()),
        (json!("main"), json!([]), Value::Null)
    );
}

#[test]
fn commit_then_push_to_a_local_bare_remote() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = repo_and_worktree(t.path());
    let bare = t.path().join("remote.git");
    sh(t.path(), &["init", "-q", "--bare", bare.to_str().unwrap()]);
    sh(&root, &["remote", "add", "origin", bare.to_str().unwrap()]);
    let path = wt.to_str().unwrap();

    assert!(run(&git(), "scm.commit", json!({ "path": path, "message": "nothing" })).is_err(), "変更が無ければ失敗");
    fs::write(wt.join("new.txt"), "n\n").unwrap();
    let hash = scm("scm.commit", json!({ "path": path, "message": "add new" }))["hash"].as_str().unwrap().to_string();
    assert_eq!(sh(&wt, &["log", "-1", "--format=%h %s"]), format!("{hash} add new"));
    assert_eq!(sh(&wt, &["status", "--porcelain"]), "", "all はまだ追加していないファイルも含める");

    scm("scm.push", json!({ "path": path }));
    assert_eq!(sh(&bare, &["log", "-1", "--format=%s", "asterism/fix"]), "add new");
    assert_eq!(sh(&wt, &["rev-parse", "--abbrev-ref", "@{upstream}"]), "origin/asterism/fix");
    let err = run(&git(), "scm.push", json!({ "path": path, "remote": "nowhere" })).unwrap_err();
    assert!(!err.message.is_empty());
}

#[test]
fn a_folder_that_is_not_the_top_of_a_repository_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let (_, wt) = repo_and_worktree(t.path());
    let sub = wt.join("sub");
    fs::create_dir_all(&sub).unwrap();
    let err = run(&git(), "scm.changes", json!({ "path": sub.to_str().unwrap() })).unwrap_err();
    assert!(err.message.contains("ルート"), "{}", err.message);
}

#[test]
fn diff_follows_the_context_and_whitespace_settings() {
    let t = tempfile::tempdir().unwrap();
    let (_, wt) = repo_and_worktree(t.path());
    fs::write(wt.join("a.txt"), "one\ntwo  \nthree \n").unwrap();
    let path = wt.to_str().unwrap();
    let d = scm("scm.diff", json!({ "path": path, "file": "a.txt", "context": 0 }));
    let kinds: Vec<&str> =
        d["hunks"][0]["lines"].as_array().unwrap().iter().map(|l| l["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["del", "add"], "前後の行を出さない");
    let w = scm("scm.diff", json!({ "path": path, "file": "a.txt", "ignoreWhitespace": true }));
    assert_eq!(w["hunks"], json!([]), "空白だけの違いは出さない");
    assert!(w["from"].is_string());
}

#[test]
fn staging_a_file_replaced_by_a_folder_stages_only_its_deletion() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("repo");
    fs::create_dir_all(&dir).unwrap();
    sh(&dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("foo"), "file\n").unwrap();
    sh(&dir, &["add", "."]);
    sh(&dir, &["commit", "-q", "-m", "first"]);
    fs::remove_file(dir.join("foo")).unwrap();
    fs::create_dir_all(dir.join("foo")).unwrap();
    fs::write(dir.join("foo/extra"), "new\n").unwrap();
    scm("scm.stage", json!({ "path": dir.to_str().unwrap(), "files": ["foo"] }));
    let staged = sh(&dir, &["diff", "--cached", "--name-status"]);
    assert_eq!(staged.trim(), "D\tfoo", "フォルダの中のファイルは足さない: {staged}");
    // フォルダの中もステージした後で、ファイルの削除だけを外すことはできない（外すと中の変更まで外れる）
    scm("scm.stage", json!({ "path": dir.to_str().unwrap(), "files": ["foo/extra"] }));
    assert!(run(&git(), "scm.unstage", json!({ "path": dir.to_str().unwrap(), "files": ["foo"] })).is_err());
    assert!(sh(&dir, &["diff", "--cached", "--name-only"]).contains("foo/extra"), "中の変更は残る");
    // 中の変更も一緒に選べば外せる（全部のステージの取り消しなど）
    scm("scm.unstage", json!({ "path": dir.to_str().unwrap(), "files": ["foo", "foo/extra"] }));
    assert_eq!(sh(&dir, &["diff", "--cached", "--name-only"]).trim(), "", "全部外れる");
}

#[test]
fn staging_a_submodule_update_does_not_stage_its_removal() {
    let t = tempfile::tempdir().unwrap();
    let (lib, dir) = (t.path().join("lib"), t.path().join("repo"));
    for d in [&lib, &dir] {
        fs::create_dir_all(d).unwrap();
        sh(d, &["init", "-q", "-b", "main"]);
        sh(d, &["commit", "-q", "--allow-empty", "-m", "first"]);
    }
    sh(&dir, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", lib.to_str().unwrap(), "lib"]);
    sh(&dir, &["commit", "-q", "-m", "add lib"]);
    sh(&dir.join("lib"), &["commit", "-q", "--allow-empty", "-m", "update"]);
    scm("scm.stage", json!({ "path": dir.to_str().unwrap(), "files": ["lib"] }));
    let staged = sh(&dir, &["diff", "--cached", "--name-status"]);
    assert_eq!(staged.trim(), "M\tlib", "更新としてステージする（削除にしない）: {staged}");
}

#[test]
fn stage_unstage_files_and_amend_even_before_the_first_commit() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("fresh");
    fs::create_dir_all(&dir).unwrap();
    sh(&dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("a.txt"), "a\n").unwrap();
    fs::write(dir.join("-n"), "dash\n").unwrap();
    let path = dir.to_str().unwrap();
    scm("scm.stage", json!({ "path": path, "files": ["a.txt", "-n"] }));
    assert_eq!(
        sh(&dir, &["diff", "--cached", "--name-only"]).trim(),
        "-n\na.txt",
        "- で始まる名前もファイルとして扱う"
    );
    fs::write(dir.join("-n"), "dash, edited after staging\n").unwrap();
    scm("scm.unstage", json!({ "path": path, "files": ["-n"] }));
    assert_eq!(
        sh(&dir, &["diff", "--cached", "--name-only"]).trim(),
        "a.txt",
        "コミットが無くても、ステージの後に編集していても外せる"
    );
    scm("scm.commit", json!({ "path": path, "message": "first", "all": false }));
    scm("scm.unstage", json!({ "path": path, "files": ["a.txt"] }));
    scm("scm.stage", json!({ "path": path, "files": ["-n"] }));
    scm("scm.commit", json!({ "path": path, "message": "", "all": false, "amend": true }));
    assert_eq!(sh(&dir, &["log", "--format=%s"]).trim(), "first", "amend は直前のコミットを直し、メッセージはそのまま");
    assert_eq!(sh(&dir, &["show", "--name-only", "--format="]).trim(), "-n\na.txt");
}

#[test]
fn search_finds_tracked_and_untracked_text_but_not_ignored_or_binary_files() {
    let t = tempfile::tempdir().unwrap();
    let (_, wt) = repo_and_worktree(t.path());
    fs::write(wt.join(".gitignore"), "skip.txt\n").unwrap();
    fs::write(wt.join("new.txt"), "Two words\n").unwrap();
    fs::write(wt.join("skip.txt"), "two\n").unwrap();
    fs::write(wt.join("bin.dat"), b"two\0\x01").unwrap();
    let got = scm("scm.search", json!({ "path": wt.to_str().unwrap(), "query": "TWO" }));
    assert_eq!(
        got["matches"],
        json!([{ "path": "a.txt", "line": 2, "text": "two" }, { "path": "new.txt", "line": 1, "text": "Two words" }])
    );
    // オプションに見える文字列もそのまま探す
    let dash = scm("scm.search", json!({ "path": wt.to_str().unwrap(), "query": "-v" }));
    assert_eq!(dash["matches"], json!([]));
}

#[test]
fn unstaging_a_rename_puts_back_both_names_and_names_are_not_patterns() {
    let t = tempfile::tempdir().unwrap();
    let (root, _) = repo_and_worktree(t.path());
    let path = root.to_str().unwrap();
    sh(&root, &["mv", "old name.txt", "renamed.txt"]);
    scm("scm.unstage", json!({ "path": path, "files": ["renamed.txt"] }));
    assert_eq!(sh(&root, &["diff", "--cached", "--name-only"]).trim(), "", "前の名前の削除もステージから外れる");
    // [ab].txt はパターンなら a.txt にも一致するが、名前のとおりのファイルだけを扱う
    fs::write(root.join("[ab].txt"), "x\n").unwrap();
    fs::write(root.join("a.txt"), "changed\n").unwrap();
    scm("scm.stage", json!({ "path": path, "files": ["[ab].txt"] }));
    assert_eq!(sh(&root, &["diff", "--cached", "--name-only"]).trim(), "[ab].txt");
}

#[test]
fn an_untracked_diff_does_not_read_through_a_linked_folder() {
    let t = tempfile::tempdir().unwrap();
    let (root, _) = repo_and_worktree(t.path());
    let outside = t.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), "SECRET\n").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
    let err = run(
        &git(),
        "scm.diff",
        json!({ "path": root.to_str().unwrap(), "file": "link/secret.txt", "untracked": true }),
    )
    .unwrap_err();
    assert!(err.message.contains("リンク"), "{}", err.message);
}

#[test]
fn a_japanese_file_replaced_by_a_folder_cannot_unstage_only_its_deletion() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("repo");
    fs::create_dir_all(&dir).unwrap();
    sh(&dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("資料"), "file\n").unwrap();
    sh(&dir, &["add", "."]);
    sh(&dir, &["commit", "-q", "-m", "first"]);
    fs::remove_file(dir.join("資料")).unwrap();
    fs::create_dir_all(dir.join("資料")).unwrap();
    fs::write(dir.join("資料/中身"), "new\n").unwrap();
    let path = dir.to_str().unwrap();
    scm("scm.stage", json!({ "path": path, "files": ["資料", "資料/中身"] }));
    assert!(run(&git(), "scm.unstage", json!({ "path": path, "files": ["資料"] })).is_err());
    let staged = sh(&dir, &["-c", "core.quotePath=false", "diff", "--cached", "--name-only"]);
    assert!(staged.contains("資料/中身"), "中の変更は残る: {staged}");
}

#[test]
fn a_failed_commit_of_everything_puts_back_what_was_staged() {
    let t = tempfile::tempdir().unwrap();
    let (root, _) = repo_and_worktree(t.path());
    let path = root.to_str().unwrap();
    // 手元だけの変更を skip-worktree で隠したファイル（戻した後も印が残り、次の全部コミットに入らないこと）
    fs::write(root.join("local.txt"), "shared\n").unwrap();
    sh(&root, &["add", "local.txt"]);
    sh(&root, &["commit", "-q", "-m", "local"]);
    fs::write(root.join("local.txt"), "secret\n").unwrap();
    sh(&root, &["update-index", "--skip-worktree", "local.txt"]);
    fs::write(root.join("a.txt"), "edited\n").unwrap();
    fs::write(root.join("new.txt"), "new\n").unwrap();
    scm("scm.stage", json!({ "path": path, "files": ["a.txt"] }));
    let hook = root.join(".git/hooks/pre-commit");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    // 整形して失敗するフック（ステージの後にファイルを書き換える）でも戻す
    fs::write(&hook, "#!/bin/sh\necho fixed > new.txt\nexit 1\n").unwrap();
    fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    assert!(run(&git(), "scm.commit", json!({ "path": path, "message": "all", "all": true })).is_err());
    assert_eq!(sh(&root, &["diff", "--cached", "--name-only"]), "a.txt", "選んでいたステージだけが残る");
    assert!(sh(&root, &["ls-files", "-v", "local.txt"]).starts_with('S'), "skip-worktree の印が残る");
}

#[test]
fn diffs_of_dash_names_and_nested_repositories_open_and_huge_untracked_files_are_refused() {
    let t = tempfile::tempdir().unwrap();
    let (root, _) = repo_and_worktree(t.path());
    let path = root.to_str().unwrap();
    fs::write(root.join("-n"), "dash\n").unwrap();
    let dash = scm("scm.diff", json!({ "path": path, "file": "-n", "untracked": true }));
    assert!(dash.to_string().contains("dash"), "{dash}");
    fs::create_dir_all(root.join("sub")).unwrap();
    sh(&root.join("sub"), &["init", "-q"]);
    fs::write(root.join("sub/f"), "x\n").unwrap();
    assert!(kinds(&scm("scm.changes", json!({ "path": path }))).contains(&("sub/".into(), "?".into())));
    scm("scm.diff", json!({ "path": path, "file": "sub/", "untracked": true }));
    fs::write(root.join("big.log"), "x\n".repeat(5 * 1024 * 1024)).unwrap();
    let err = run(&git(), "scm.diff", json!({ "path": path, "file": "big.log", "untracked": true })).unwrap_err();
    assert!(err.message.contains("大きすぎる"), "{}", err.message);
    // 大きなバイナリは「違う」の 1 行なので開ける
    fs::File::create(root.join("big.bin")).unwrap().set_len(9 * 1024 * 1024).unwrap();
    scm("scm.diff", json!({ "path": path, "file": "big.bin", "untracked": true }));
}

#[test]
fn capped_output_stops_reading_at_the_limit() {
    let t = tempfile::tempdir().unwrap();
    let (root, _) = repo_and_worktree(t.path());
    let args = ["show", "HEAD:a.txt"];
    assert_eq!(git().run_capped(&root, &args, &[0], 3).unwrap(), (b"one".to_vec(), true));
    assert_eq!(git().run_capped(&root, &args, &[0], 100).unwrap(), (b"one\ntwo\nthree \n".to_vec(), false));
    assert!(git().run_capped(&root, &["show", "HEAD:nope"], &[0], 100).is_err());
}

/// コミットが 1 つ（base.txt）あるリポジトリ。
fn one_commit_repo(t: &Path) -> std::path::PathBuf {
    let dir = t.join("repo");
    fs::create_dir_all(&dir).unwrap();
    sh(&dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("base.txt"), "base\n").unwrap();
    sh(&dir, &["add", "-A"]);
    sh(&dir, &["commit", "-q", "-m", "base"]);
    dir
}

/// 画面が読んだときのステージ済みの印（`scm.status` の stagedId）
fn staged_id(path: &str) -> Value {
    scm("scm.status", json!({ "path": path }))["stagedId"].clone()
}

/// 画面が見ていたステージ済み（`stagedId`）と今のステージ済みが違えば、コミットせずに断る（ターミナルで git add・git reset したとき）
#[test]
fn commit_refuses_when_the_staged_files_changed_since_the_screen_read_them() {
    let t = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let dir = one_commit_repo(t.path());
    fs::write(dir.join("a.ts"), "a\n").unwrap();
    fs::write(dir.join("b.ts"), "b\n").unwrap();
    let path = dir.to_str().unwrap();
    let head = || sh(&dir, &["rev-parse", "HEAD"]);
    let index = || sh(&dir, &["diff", "--cached", "--name-only"]);
    let before = head();

    // 画面ではステージ済みが 0 件 → ターミナルで git add a.ts → 画面から全部コミット
    let empty = staged_id(path);
    sh(&dir, &["add", "a.ts"]);
    let err = run(&git(), "scm.commit", json!({ "path": path, "message": "all", "all": true, "stagedId": empty }))
        .unwrap_err();
    assert!(err.message.contains("ステージ"), "{}", err.message);
    assert_eq!(
        (head(), index().trim().to_string()),
        (before.clone(), "a.ts".into()),
        "コミットせず、ステージもそのまま"
    );

    // 逆向き: 画面では a.ts がステージ済み → ターミナルで git reset → ステージ済みだけをコミット（amend も）
    let seen = staged_id(path);
    sh(&dir, &["reset", "-q"]);
    for amend in [false, true] {
        let args = json!({ "path": path, "message": "x", "all": false, "amend": amend, "stagedId": seen });
        assert!(run(&git(), "scm.commit", args).is_err(), "amend: {amend}");
        assert_eq!(head(), before, "amend: {amend}");
    }

    // 画面と同じなら、コミットする
    sh(&dir, &["add", "a.ts", "b.ts"]);
    let seen = staged_id(path);
    scm("scm.commit", json!({ "path": path, "message": "ab", "all": false, "stagedId": seen }));
    assert_eq!(sh(&dir, &["show", "--name-only", "--format="]).trim(), "a.ts\nb.ts");

    // ターミナルでコミットされたあと、古い表示のまま amend すると、表示にない直前のコミットを直してしまう
    fs::write(dir.join("c.ts"), "c\n").unwrap();
    sh(&dir, &["add", "c.ts"]);
    let seen = staged_id(path);
    sh(&dir, &["commit", "-q", "-m", "c"]);
    let after = head();
    let args = json!({ "path": path, "message": "", "all": false, "amend": true, "stagedId": seen });
    assert!(run(&git(), "scm.commit", args).is_err());
    assert_eq!(head(), after);

    // ステージ済みが 0 件のまま、ターミナルで git commit -am されたあとの amend（差分はどちらも空）
    let seen = staged_id(path);
    fs::write(dir.join("c.ts"), "c2\n").unwrap();
    sh(&dir, &["commit", "-q", "-am", "z"]);
    let after = head();
    let args = json!({ "path": path, "message": "", "all": true, "amend": true, "stagedId": seen });
    assert!(run(&git(), "scm.commit", args).is_err());
    assert_eq!(head(), after);
}

/// パスの一覧が同じでも、名前の変更の検出で増えた削除や、同じパスの中身の入れ替えは表示と違うので断る
#[test]
fn commit_refuses_a_rename_or_new_content_behind_the_same_staged_paths() {
    let t = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let dir = one_commit_repo(t.path());
    let path = dir.to_str().unwrap();
    let before = sh(&dir, &["rev-parse", "HEAD"]);
    let commit =
        |id: &Value| run(&git(), "scm.commit", json!({ "path": path, "message": "x", "all": false, "stagedId": id }));

    // A b.txt（base.txt を写したもの）を見ていた → ターミナルで git rm base.txt → R base.txt → b.txt になる
    fs::copy(dir.join("base.txt"), dir.join("b.txt")).unwrap();
    sh(&dir, &["add", "b.txt"]);
    let seen = staged_id(path);
    sh(&dir, &["rm", "-q", "base.txt"]);
    assert!(commit(&seen).is_err(), "表示にない base.txt の削除が入る");
    assert_eq!(sh(&dir, &["rev-parse", "HEAD"]), before);

    // 同じ b.txt を中身だけ変えて git add し直す
    sh(&dir, &["reset", "-q", "--", "base.txt"]);
    sh(&dir, &["checkout", "-q", "--", "base.txt"]);
    let seen = staged_id(path);
    fs::write(dir.join("b.txt"), "changed\n").unwrap();
    sh(&dir, &["add", "b.txt"]);
    assert!(commit(&seen).is_err(), "表示と違う中身が入る");
    assert_eq!(sh(&dir, &["rev-parse", "HEAD"]), before);

    // 読み直した印なら、コミットする
    commit(&staged_id(path)).unwrap();
    assert_eq!(sh(&dir, &["show", "HEAD:b.txt"]).trim(), "changed");
}

/// コミットの無いブランチと衝突の途中でも、ステージ済みの印を出す（画面は衝突の間も状態を読む）
#[test]
fn staged_id_is_available_without_commits_and_while_conflicted() {
    let t = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let dir = t.path().join("unborn");
    fs::create_dir_all(&dir).unwrap();
    sh(&dir, &["init", "-q", "-b", "main"]);
    let path = dir.to_str().unwrap();
    let empty = staged_id(path);
    fs::write(dir.join("a.txt"), "a\n").unwrap();
    sh(&dir, &["add", "a.txt"]);
    assert_ne!(staged_id(path), empty);

    let dir = one_commit_repo(t.path());
    let path = dir.to_str().unwrap();
    sh(&dir, &["checkout", "-q", "-b", "other"]);
    fs::write(dir.join("base.txt"), "other\n").unwrap();
    sh(&dir, &["commit", "-q", "-am", "other"]);
    sh(&dir, &["checkout", "-q", "main"]);
    fs::write(dir.join("base.txt"), "main\n").unwrap();
    sh(&dir, &["commit", "-q", "-am", "main"]);
    assert!(git().run(&dir, &["merge", "-q", "other"]).is_err(), "衝突する");
    assert!(staged_id(path).is_string());
}
