//! 一時フォルダの本物の git リポジトリで、エクスプローラーのファイル操作（`scm.create`・`scm.rename`）と、空のフォルダの一覧を確かめる。

use std::{fs, os::unix::fs::symlink};

use asterism_adapter_git::cli::GitCli;
use asterism_scm::{commands, files::run};
use serde_json::{Value, json};

#[test]
fn creates_and_renames_inside_the_tree_without_overwriting_or_following_links() {
    let t = tempfile::tempdir().unwrap();
    let (wt, outside) = (t.path().join("wt"), t.path().join("outside"));
    fs::create_dir_all(&wt).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let git = GitCli::isolated();
    git.run(&wt, &["init", "-q"]).unwrap();
    fs::write(wt.join("a.ts"), "keep\n").unwrap();
    fs::write(wt.join("b.ts"), "b\n").unwrap();
    symlink(&outside, wt.join("out")).unwrap();
    let path = wt.to_str().unwrap();
    let ok = |id: &str, args: Value| run(&git, id, args).unwrap_or_else(|e| panic!("{id}: {}", e.message));
    let err = |id: &str, args: Value| run(&git, id, args).unwrap_err().message;

    ok("scm.create", json!({ "path": path, "file": "src", "folder": true }));
    ok("scm.create", json!({ "path": path, "file": "src/new.ts" }));
    assert_eq!(fs::read_to_string(wt.join("src/new.ts")).unwrap(), "");
    // あるものは上書きしない
    err("scm.create", json!({ "path": path, "file": "a.ts" }));
    assert_eq!(fs::read_to_string(wt.join("a.ts")).unwrap(), "keep\n");
    // リンクのフォルダの下（作業ツリーの外）には作らない・移さない
    err("scm.create", json!({ "path": path, "file": "out/x.ts" }));
    err("scm.rename", json!({ "path": path, "from": "a.ts", "to": "out/a.ts" }));
    assert!(fs::read_dir(&outside).unwrap().next().is_none());

    // 移す先にあれば断る（fs::rename は黙って上書きする）
    assert!(err("scm.rename", json!({ "path": path, "from": "a.ts", "to": "b.ts" })).contains("すでに存在します"));
    assert_eq!(fs::read_to_string(wt.join("b.ts")).unwrap(), "b\n");
    ok("scm.rename", json!({ "path": path, "from": "a.ts", "to": "src/c.ts" }));
    assert_eq!(fs::read_to_string(wt.join("src/c.ts")).unwrap(), "keep\n");
    // 大文字小文字だけの違い（macOS の既定のファイルシステムでは同じもの）も変えられる
    ok("scm.rename", json!({ "path": path, "from": "b.ts", "to": "B.ts" }));
    assert!(fs::read_dir(&wt).unwrap().any(|e| e.unwrap().file_name() == "B.ts"));
    // リンクそのものの名前は変えられる（先は動かない）
    ok("scm.rename", json!({ "path": path, "from": "out", "to": "out2" }));
    assert!(outside.is_dir());

    // 中にファイルの無いフォルダは、末尾に / を付けて一覧に出る（まだ追加していないフォルダの中の空のフォルダも）
    ok("scm.create", json!({ "path": path, "file": "src/empty", "folder": true }));
    ok("scm.create", json!({ "path": path, "file": "docs", "folder": true }));
    ok("scm.create", json!({ "path": path, "file": "docs/inner", "folder": true }));
    // 無視されたファイルだけのフォルダと入れ子のリポジトリは、空のフォルダとして出さない
    fs::write(wt.join(".gitignore"), "*.log\n").unwrap();
    fs::create_dir_all(wt.join("logs")).unwrap();
    fs::write(wt.join("logs/x.log"), "x").unwrap();
    fs::create_dir_all(wt.join("nested")).unwrap();
    git.run(&wt.join("nested"), &["init", "-q"]).unwrap();
    let files = commands::run(&git, "scm.files", json!({ "path": path })).unwrap();
    assert_eq!(files, json!([".gitignore", "B.ts", "docs/inner/", "out2", "src/c.ts", "src/empty/", "src/new.ts"]));
}
