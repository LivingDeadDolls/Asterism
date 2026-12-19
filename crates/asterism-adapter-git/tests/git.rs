//! 一時フォルダの本物の git リポジトリで、ワークツリーの作成・状態・片付けを確かめる。
//! git は利用者の設定を読まない形（`GitCli::isolated`）で呼ぶ。

use std::{fs, path::Path};

use asterism_adapter_git::cli::GitCli;
use asterism_worktree::git::{Base, Git, Setup};

fn git() -> GitCli {
    GitCli::isolated()
}

fn sh(dir: &Path, args: &[&str]) -> String {
    git().run(dir, args).unwrap_or_else(|e| panic!("git {args:?}: {e}"))
}

/// コミットが 1 つあるリポジトリ（remote なし）。
fn repo_with_commit(dir: &Path) {
    sh(dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("README.md"), "hi\n").unwrap();
    sh(dir, &["add", "."]);
    sh(dir, &["commit", "-q", "-m", "first"]);
}

#[test]
fn creates_from_head_when_the_base_ref_is_missing_and_counts_what_would_be_lost() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wts/fix"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);

    assert_eq!(
        git().add_worktree(&root, &wt, "asterism/fix", "origin/HEAD").unwrap(),
        Base::Head { commit: sh(&root, &["rev-parse", "HEAD"]) },
        "remote が無いので HEAD から"
    );
    assert!(sh(&root, &["worktree", "list"]).contains("[asterism/fix]"));
    let s = git().status(&root, Some(&wt), "asterism/fix").unwrap();
    assert_eq!((s.uncommitted, s.unpushed, s.worktree_exists, s.branch_exists), (0, 0, true, true));

    // コミットしていない変更と、このブランチにしかないコミット
    fs::write(wt.join("a.txt"), "a\n").unwrap();
    sh(&wt, &["add", "."]);
    sh(&wt, &["commit", "-q", "-m", "a"]);
    fs::write(wt.join("b.txt"), "b\n").unwrap();
    let s = git().status(&root, Some(&wt), "asterism/fix").unwrap();
    assert_eq!((s.uncommitted, s.unpushed), (1, 1));

    // 同じブランチ・同じフォルダはもう作れない
    assert!(git().add_worktree(&root, &t.path().join("wts/other"), "asterism/fix", "HEAD").is_err());
    assert!(git().add_worktree(&root, &wt, "asterism/other", "HEAD").unwrap_err().contains("すでに存在します"));

    // 変更があると force なしでは消せない。消した後もブランチは残り、-d ではマージしていないので消せない
    assert!(git().remove_worktree(&root, &wt, false, false).is_err());
    assert!(wt.exists());
    git().remove_worktree(&root, &wt, true, false).unwrap();
    assert!(!wt.exists());
    let s = git().status(&root, Some(&wt), "asterism/fix").unwrap();
    assert_eq!((s.worktree_exists, s.branch_exists, s.unpushed), (false, true, 1));
    assert!(git().delete_branch(&root, "asterism/fix", false).is_err());
    git().delete_branch(&root, "asterism/fix", true).unwrap();
    assert!(!git().status(&root, None, "asterism/fix").unwrap().branch_exists);
}

#[test]
fn a_hand_deleted_worktree_does_not_block_its_branch_or_place_and_remote_bases_are_not_tracked() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wts/fix"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    sh(&root, &["remote", "add", "origin", "/nonexistent"]);
    sh(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git().add_worktree(&root, &wt, "asterism/fix", "origin/main").unwrap();
    assert!(git().run(&root, &["rev-parse", "--abbrev-ref", "asterism/fix@{u}"]).is_err(), "upstream にしない");

    // フォルダを手で消しても、同じ場所に作り直せて、ブランチも消せる。ほかの無くなったワークツリーの登録には触れない
    let other = t.path().join("wts/other");
    git().add_worktree(&root, &other, "asterism/other", "HEAD").unwrap();
    fs::remove_dir_all(&wt).unwrap();
    fs::remove_dir_all(&other).unwrap();
    git().add_worktree(&root, &wt, "asterism/again", "HEAD").unwrap();
    git().delete_branch(&root, "asterism/fix", true).unwrap();
    assert!(sh(&root, &["worktree", "list", "--porcelain"]).contains("branch refs/heads/asterism/other"));
}

#[test]
fn a_worktree_with_commits_on_a_detached_head_is_not_removed_even_with_force() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wts/fix"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    git().add_worktree(&root, &wt, "asterism/fix", "HEAD").unwrap();
    sh(&wt, &["checkout", "-q", "--detach"]);
    sh(&wt, &["commit", "-q", "--allow-empty", "-m", "detached"]);

    // HEAD という名前のファイルがあっても数えられる
    fs::write(wt.join("HEAD"), "x\n").unwrap();
    sh(&wt, &["add", "HEAD"]);
    sh(&wt, &["commit", "-q", "-m", "file named HEAD"]);
    let err = git().remove_worktree(&root, &wt, true, false).unwrap_err();
    assert!(err.contains("2 件"), "{err}");
    assert!(wt.exists());
    sh(&wt, &["branch", "keep"]);
    git().remove_worktree(&root, &wt, false, false).unwrap();
    assert!(!wt.exists(), "ブランチに残せば消せる");
}

#[test]
fn status_reports_the_current_branch_and_only_this_repos_worktree() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wts/fix"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    git().add_worktree(&root, &wt, "asterism/a", "HEAD").unwrap();
    git().remove_worktree(&root, &wt, false, false).unwrap();
    // 同じ場所に、別のタスク（別のブランチ）が作り直す
    git().add_worktree(&root, &wt, "asterism/b", "HEAD").unwrap();
    // git の側は今いるブランチを返す（どのタスクのものかは、core が記録と照らして決める）
    let s = git().status(&root, Some(&wt), "asterism/a").unwrap();
    assert_eq!((s.worktree_exists, s.head.as_deref()), (true, Some("asterism/b")));
    // 同じ名前のタグがあっても、ブランチの名前を返す（heads/… にしない）
    sh(&root, &["tag", "asterism/b"]);
    assert_eq!(git().status(&root, Some(&wt), "asterism/b").unwrap().head.as_deref(), Some("asterism/b"));
    // 中でブランチを切り替えても、このリポジトリのワークツリーのまま
    sh(&wt, &["switch", "-q", "-c", "asterism/c"]);
    assert!(git().status(&root, Some(&wt), "asterism/b").unwrap().worktree_exists);
    // 別のリポジトリが、同じ場所に同じブランチ名で置いたものも、このリポジトリのものとはみなさない
    git().remove_worktree(&root, &wt, false, false).unwrap();
    let other = t.path().join("other");
    fs::create_dir_all(&other).unwrap();
    repo_with_commit(&other);
    git().add_worktree(&other, &wt, "asterism/b", "HEAD").unwrap();
    assert!(!git().status(&root, Some(&wt), "asterism/b").unwrap().worktree_exists);
}

#[test]
fn a_repo_without_commits_gets_an_empty_branch() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(&root).unwrap();
    sh(&root, &["init", "-q"]);
    assert_eq!(git().add_worktree(&root, &wt, "asterism/first", "origin/HEAD").unwrap(), Base::Orphan);
    let s = git().status(&root, Some(&wt), "asterism/first").unwrap();
    assert!(s.worktree_exists);
    assert!(!s.branch_exists, "空のブランチはコミットするまで ref が無い");
}

#[test]
fn a_folder_that_is_not_the_top_of_a_repo_is_refused_without_touching_the_outer_repo() {
    let t = tempfile::tempdir().unwrap();
    let outer = t.path().join("outer");
    fs::create_dir_all(outer.join("plain")).unwrap();
    repo_with_commit(&outer);
    let before = sh(&outer, &["branch", "--list"]);

    let plain = outer.join("plain");
    let err = git().add_worktree(&plain, &t.path().join("wt"), "asterism/x", "HEAD").unwrap_err();
    assert!(err.contains("ではありません"), "{err}");
    assert!(git().status(&plain, None, "main").is_err());
    assert!(git().delete_branch(&plain, "main", true).is_err());
    assert_eq!(sh(&outer, &["branch", "--list"]), before, "外のリポジトリにブランチを作っていない・消していない");
    assert!(!t.path().join("wt").exists());
    assert!(git().add_worktree(&t.path().join("nope"), &t.path().join("wt"), "b", "HEAD").is_err(), "無いフォルダ");
}

#[test]
fn setup_copies_links_and_runs_commands_and_stops_at_the_first_failure() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
    repo_with_commit(&root);
    fs::write(root.join(".env.local"), "SECRET=1\n").unwrap();
    fs::write(root.join("README.md"), "changed in the main checkout\n").unwrap();
    git().add_worktree(&root, &wt, "asterism/s", "HEAD").unwrap();

    let setup = Setup {
        copy: vec![".env*".into(), "README.md".into()],
        symlink: vec!["node_modules".into()],
        commands: vec!["echo ready > ready.txt".into(), "exit 3".into(), "touch never.txt".into()],
    };
    let r = git().setup(&root, &wt, &setup);
    assert_eq!(r.copied, [".env.local"], "ワークツリーにもうある README.md は上書きしない");
    assert_eq!(fs::read_to_string(wt.join("README.md")).unwrap(), "hi\n");
    assert_eq!(r.linked, ["node_modules"]);
    assert!(fs::symlink_metadata(wt.join("node_modules")).unwrap().file_type().is_symlink());
    assert_eq!(r.ran.iter().map(|c| c.ok).collect::<Vec<_>>(), [true, false]);
    assert!(r.error.is_some());
    assert!(wt.join("ready.txt").exists() && !wt.join("never.txt").exists());
    assert!(wt.exists(), "準備が失敗してもワークツリーは消さない");

    let outside = Setup { copy: vec!["../*".into()], ..Default::default() };
    assert!(git().setup(&root, &wt, &outside).error.unwrap().contains("リポジトリの中"));
}

#[test]
fn the_same_place_is_compared_by_its_real_path_even_after_it_is_gone() {
    // macOS の /tmp と /private/tmp のように、リンクを通した書き方と実体の書き方
    let t = tempfile::tempdir().unwrap();
    let real = t.path().join("real");
    fs::create_dir_all(real.join("web-app/src")).unwrap();
    let link = t.path().join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let same = |a: &Path, b: &Path| git().same_place(a, b);
    assert!(same(&link.join("web-app"), &real.join("web-app")), "在る場所");
    assert!(same(&link.join("web-app/"), &real.join("web-app/src/..")), "末尾の / と ..");
    assert!(same(&link.join("wts/gone"), &real.join("wts/gone")), "親ごと無い場所");
    assert!(same(&link.join("wts/x/../gone"), &real.join("wts/gone")), "無い場所の ..");
    assert!(!same(&link.join("web-app"), &real.join("web-app/src")));
    assert!(!same(&link.join("wts/gone"), &real.join("wts/other")));
}

#[test]
fn setup_does_not_write_through_a_symlink_the_branch_put_in_the_worktree() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt, outside) = (t.path().join("repo"), t.path().join("wt"), t.path().join("outside"));
    fs::create_dir_all(&outside).unwrap();
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    // 分岐元のブランチでは conf がワークツリーの外を指すリンク。本体の作業ツリーでは conf/ は普通のフォルダ
    sh(&root, &["checkout", "-q", "-b", "linked"]);
    std::os::unix::fs::symlink(&outside, root.join("conf")).unwrap();
    sh(&root, &["add", "conf"]);
    sh(&root, &["commit", "-q", "-m", "link"]);
    sh(&root, &["checkout", "-q", "main"]);
    fs::create_dir_all(root.join("conf")).unwrap();
    fs::write(root.join("conf/.env"), "SECRET=1\n").unwrap();
    git().add_worktree(&root, &wt, "asterism/l", "linked").unwrap();

    let r = git().setup(&root, &wt, &Setup { copy: vec!["conf/.env".into()], ..Default::default() });
    assert!(r.copied.is_empty(), "{:?}", r.copied);
    assert!(!outside.join(".env").exists(), "ワークツリーの外に書かない");
}

#[test]
fn setup_does_not_copy_into_a_submodule() {
    let t = tempfile::tempdir().unwrap();
    let (lib, root, wt) = (t.path().join("lib"), t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(&lib).unwrap();
    sh(&lib, &["init", "-q", "-b", "main"]);
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "first"]);
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    sh(&root, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", lib.to_str().unwrap(), "lib"]);
    sh(&root, &["commit", "-q", "-m", "add lib"]);
    fs::write(root.join(".env"), "A=1\n").unwrap();
    fs::write(root.join("lib/.env"), "B=1\n").unwrap();
    git().add_worktree(&root, &wt, "asterism/sub", "HEAD").unwrap();
    // サブモジュールの中は git check-ignore が受け付けないので、そこへは写さない（写すと準備が全部失敗する）
    let r = git().setup(&root, &wt, &Setup { copy: vec!["**/.env".into()], ..Default::default() });
    assert_eq!((r.copied, r.error), (vec![".env".to_string()], None));
}

#[test]
fn setup_commands_run_after_the_copies_are_ignored() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    fs::write(root.join(".env.local"), "SECRET=1\n").unwrap();
    git().add_worktree(&root, &wt, "asterism/x", "HEAD").unwrap();
    // 準備のコマンドが全部をステージしても、コピーした秘密のファイルは拾わない
    let setup = Setup { copy: vec![".env*".into()], commands: vec!["git add -A".into()], ..Default::default() };
    assert_eq!(git().setup(&root, &wt, &setup).error, None);
    assert!(!sh(&wt, &["diff", "--cached", "--name-only"]).contains(".env.local"));
}

#[test]
fn a_copy_that_gitignore_unignores_is_removed_and_a_later_failure_still_ignores_the_copies() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    fs::write(root.join(".env.local"), "SECRET=1\n").unwrap();
    // .gitignore の ! の行は info/exclude より強い
    fs::write(root.join(".gitignore"), "!/.env.local\n").unwrap();
    sh(&root, &["add", ".gitignore"]);
    sh(&root, &["commit", "-q", "-m", "unignore"]);
    git().add_worktree(&root, &wt, "asterism/x", "HEAD").unwrap();
    let setup = Setup { copy: vec![".env*".into()], commands: vec!["git add -A".into()], ..Default::default() };
    let r = git().setup(&root, &wt, &setup);
    assert!(r.error.as_deref().is_some_and(|e| e.contains(".env.local")), "{r:?}");
    assert!(!wt.join(".env.local").exists() && r.ran.is_empty(), "取り除いて、コマンドは流さない");
    let exclude = fs::read_to_string(root.join(".git/info/exclude")).unwrap_or_default();
    assert!(!exclude.contains(".env.local"), "足した無視の区画も外す: {exclude}");

    // コピーの後でリンクが失敗しても、コピーしたものは無視させる
    let wt2 = t.path().join("wt2");
    fs::write(root.join(".env.dev"), "X=1\n").unwrap();
    git().add_worktree(&root, &wt2, "asterism/y", "HEAD").unwrap();
    let setup = Setup { copy: vec![".env.dev".into()], symlink: vec!["../shared".into()], ..Default::default() };
    assert!(git().setup(&root, &wt2, &setup).error.is_some());
    assert_eq!(sh(&wt2, &["ls-files", "--others", "--exclude-standard"]), "");
}

#[test]
fn what_setup_copies_or_links_is_ignored_so_commit_all_does_not_take_it() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
    repo_with_commit(&root);
    // よくある書き方: 末尾の / はフォルダにしか当たらないので、symlink は無視されない
    fs::write(root.join(".gitignore"), "node_modules/\n").unwrap();
    fs::write(root.join(".env.local"), "SECRET=1\n").unwrap();
    git().add_worktree(&root, &wt, "asterism/x", "HEAD").unwrap();
    // 末尾の / があっても同じフォルダのリンクになる
    let setup = Setup { copy: vec![".env*".into()], symlink: vec!["node_modules/".into()], ..Default::default() };
    assert_eq!(git().setup(&root, &wt, &setup).error, None);
    assert_eq!(sh(&wt, &["ls-files", "--others", "--exclude-standard"]), "", "コピーもリンクも未追加に出ない");
    // 2 つ目のワークツリーも同じ準備をする。無視の一覧はワークツリーごとの区画（K65）
    let wt2 = t.path().join("wt2");
    git().add_worktree(&root, &wt2, "asterism/y", "HEAD").unwrap();
    git().setup(&root, &wt2, &setup);
    let read = || fs::read_to_string(root.join(".git/info/exclude")).unwrap();
    assert_eq!(read().matches("/.env.local\n").count(), 2, "{}", read());
    // 1 つ目を消しても、2 つ目の分は残る（2 つ目でコピーしたものは未追加に出ない）
    git().remove_worktree(&root, &wt, true, false).unwrap();
    assert_eq!(read().matches("/.env.local\n").count(), 1, "{}", read());
    assert_eq!(sh(&wt2, &["ls-files", "--others", "--exclude-standard"]), "");
    // 全部消すと、本体のチェックアウトで同じ名前のファイルが、また未追加に出る
    git().remove_worktree(&root, &wt2, true, false).unwrap();
    assert!(!read().contains("/.env.local"), "{}", read());
    assert!(sh(&root, &["ls-files", "--others", "--exclude-standard"]).contains(".env.local"));
}

#[test]
fn preparing_worktrees_at_once_keeps_every_ignore_block_and_an_unreadable_list_is_left_alone() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("repo");
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    fs::write(root.join(".env.local"), "SECRET=1\n").unwrap();
    let setup = Setup { copy: vec![".env*".into()], ..Default::default() };
    let wts: Vec<_> = (0..6).map(|i| t.path().join(format!("wt{i}"))).collect();
    for (i, wt) in wts.iter().enumerate() {
        git().add_worktree(&root, wt, &format!("asterism/c{i}"), "HEAD").unwrap();
    }
    // 同じリポジトリのワークツリーを同時に準備しても、どの区画も消えない
    std::thread::scope(|s| {
        for wt in &wts {
            let (root, setup) = (&root, &setup);
            s.spawn(move || assert_eq!(git().setup(root, wt, setup).error, None));
        }
    });
    let read = || fs::read_to_string(root.join(".git/info/exclude")).unwrap();
    assert_eq!(read().matches("/.env.local\n").count(), 6, "{}", read());
    // 読めない（UTF-8 でない）無視の一覧は、作り直さずにそのまま残す
    fs::write(root.join(".git/info/exclude"), [b'#', 0xff, b'\n']).unwrap();
    let wt = t.path().join("wt-bad");
    git().add_worktree(&root, &wt, "asterism/bad", "HEAD").unwrap();
    assert!(git().setup(&root, &wt, &setup).error.is_some());
    assert_eq!(fs::read(root.join(".git/info/exclude")).unwrap(), [b'#', 0xff, b'\n']);
    assert!(!wt.join(".env.local").exists(), "無視させられなかった写しは取り除く");
}

#[test]
fn untracked_files_are_counted_and_kept_even_when_git_hides_them() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wts/fix"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    // 利用者の設定で未追跡のファイルを status に出さない
    sh(&root, &["config", "status.showUntrackedFiles", "no"]);
    git().add_worktree(&root, &wt, "asterism/fix", "HEAD").unwrap();
    fs::create_dir_all(wt.join("src")).unwrap();
    fs::write(wt.join("src/new.rs"), "x\n").unwrap();
    assert_eq!(git().status(&root, Some(&wt), "asterism/fix").unwrap().uncommitted, 1, "未追跡のファイルも数える");
    let err = git().remove_worktree(&root, &wt, false, false).unwrap_err();
    assert!(err.contains("新しいファイル"), "{err}");
    assert!(wt.join("src/new.rs").exists(), "強制を選んでいなければ消さない");
    git().remove_worktree(&root, &wt, true, false).unwrap();
    assert!(!wt.exists());
}

#[test]
fn a_clean_worktree_with_an_initialized_submodule_is_removed_without_force() {
    let t = tempfile::tempdir().unwrap();
    let (lib, root, wt) = (t.path().join("lib"), t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(&lib).unwrap();
    sh(&lib, &["init", "-q", "-b", "main"]);
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "first"]);
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    sh(&root, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", lib.to_str().unwrap(), "lib"]);
    sh(&root, &["commit", "-q", "-m", "add lib"]);
    git().add_worktree(&root, &wt, "asterism/sub", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    // サブモジュールの中の新しいファイルは失われる変更なので、強制でなければ消さない（サブモジュールの設定で隠していても）
    sh(&wt.join("lib"), &["config", "status.showUntrackedFiles", "no"]);
    fs::write(wt.join("lib/new.txt"), "x\n").unwrap();
    assert_eq!(git().status(&root, Some(&wt), "asterism/sub").unwrap().uncommitted, 1);
    assert!(git().remove_worktree(&root, &wt, false, false).is_err());
    assert!(wt.join("lib/new.txt").exists());
    fs::remove_file(wt.join("lib/new.txt")).unwrap();
    git().remove_worktree(&root, &wt, false, false).unwrap();
    assert!(!wt.exists());
}

/// サブモジュール lib を記録したリポジトリと、サブモジュールを初期化したワークツリー（asterism/sub）。
fn worktree_with_submodule(t: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let (lib, root, wt) = (t.join("lib"), t.join("repo"), t.join("wt"));
    fs::create_dir_all(&lib).unwrap();
    sh(&lib, &["init", "-q", "-b", "main"]);
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "first"]);
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    sh(&root, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", lib.to_str().unwrap(), "lib"]);
    sh(&root, &["commit", "-q", "-m", "add lib"]);
    git().add_worktree(&root, &wt, "asterism/sub", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    (root, wt)
}

#[test]
fn a_commit_only_in_a_submodule_is_counted_and_blocks_removal_without_force() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = worktree_with_submodule(t.path());
    // サブモジュールの中でコミットし、親でもその版を記録してコミットする（status は空になる）
    sh(&wt.join("lib"), &["commit", "-q", "--allow-empty", "-m", "local"]);
    sh(&wt, &["add", "lib"]);
    sh(&wt, &["commit", "-q", "-m", "bump lib"]);
    let s = git().status(&root, Some(&wt), "asterism/sub").unwrap();
    assert_eq!(
        (s.uncommitted, s.unpushed, s.submodule_unpushed),
        (0, 1, 1),
        "親のコミット 1 件（ブランチに残る）と、サブモジュールにしか無いコミット 1 件（ワークツリーと一緒に消える）"
    );
    let err = git().remove_worktree(&root, &wt, false, false).unwrap_err();
    assert!(err.contains("サブモジュール"), "{err}");
    // コミットしていない変更の force だけでは、サブモジュールのコミットは消さない
    assert!(git().remove_worktree(&root, &wt, true, false).unwrap_err().contains("サブモジュール"));
    assert!(wt.join("lib").exists(), "失われると知らせていなければ消さない");
    git().remove_worktree(&root, &wt, false, true).unwrap();
    assert!(!wt.exists());
}

#[test]
fn a_worktree_whose_submodule_was_deinitialized_is_removed_unless_it_holds_local_commits() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = worktree_with_submodule(t.path());
    // deinit しても git dir（modules/）は残り、git は --force なしでは消さない
    sh(&wt, &["submodule", "deinit", "-q", "lib"]);
    git().remove_worktree(&root, &wt, false, false).unwrap();
    assert!(!wt.exists());

    let t = tempfile::tempdir().unwrap();
    let (root, wt) = worktree_with_submodule(t.path());
    // deinit した後も、modules/ にしか無いコミットは失われるので数えて断る
    sh(&wt.join("lib"), &["commit", "-q", "--allow-empty", "-m", "local"]);
    sh(&wt, &["submodule", "deinit", "-q", "-f", "lib"]);
    let s = git().status(&root, Some(&wt), "asterism/sub").unwrap();
    assert_eq!((s.unpushed, s.submodule_unpushed), (0, 1));
    assert!(git().remove_worktree(&root, &wt, false, false).unwrap_err().contains("サブモジュール"));
    assert!(wt.exists());
}

#[test]
fn an_embedded_repository_missing_from_gitmodules_does_not_break_the_status_but_blocks_removal() {
    let t = tempfile::tempdir().unwrap();
    let (root, wt) = (t.path().join("repo"), t.path().join("wt"));
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    git().add_worktree(&root, &wt, "asterism/inner", "HEAD").unwrap();
    // 中に .git を持つフォルダをそのまま add する（.gitmodules に無いので git submodule foreach が失敗する）
    fs::create_dir_all(wt.join("inner")).unwrap();
    sh(&wt.join("inner"), &["init", "-q", "-b", "main"]);
    sh(&wt.join("inner"), &["commit", "-q", "--allow-empty", "-m", "local"]);
    sh(&wt, &["add", "inner"]);
    sh(&wt, &["commit", "-q", "-m", "add inner"]);
    let s = git().status(&root, Some(&wt), "asterism/inner").unwrap();
    assert_eq!(s.uncommitted, 0);
    assert!(s.submodule_unknown > 0, "数えられないことを知らせる");
    assert!(git().remove_worktree(&root, &wt, false, false).unwrap_err().contains("サブモジュール"));
    assert!(git().remove_worktree(&root, &wt, true, false).unwrap_err().contains("サブモジュール"));
    assert!(wt.join("inner/.git").exists());
    // 確かめられないと知らせたうえで押されたら消す（git も中の .git を理由に断らない）
    git().remove_worktree(&root, &wt, false, true).unwrap();
    assert!(!wt.exists());
}

/// コミット A・B（main は B）を持つ lib を、file:// でサブモジュールにしたリポジトリ。`pin` で親が記録する lib のコミットを選ぶ
fn repo_pinning_lib(t: &Path, pin: impl FnOnce(&Path) -> String) -> std::path::PathBuf {
    let (lib, root) = (t.join("lib"), t.join("repo"));
    fs::create_dir_all(&lib).unwrap();
    sh(&lib, &["init", "-q", "-b", "main"]);
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "A"]);
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "B"]);
    // 先端でないコミットを --depth 1 で取れるように
    sh(&lib, &["config", "uploadpack.allowAnySHA1InWant", "true"]);
    let commit = pin(&lib);
    fs::create_dir_all(&root).unwrap();
    repo_with_commit(&root);
    let url = format!("file://{}", lib.display());
    sh(&root, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", &url, "lib"]);
    sh(&root.join("lib"), &["checkout", "-q", &commit]);
    sh(&root, &["add", "lib"]);
    sh(&root, &["commit", "-q", "-m", "add lib"]);
    root
}

#[test]
fn a_submodule_pinned_to_a_tag_only_is_counted_and_removed_after_the_warning() {
    // タグだけが指すコミット（どのブランチにも無い）に固定したもの。HEAD がそこにあるので数え、
    // 知らせたうえでなら消せる（手元のタグの件は local_tags_and_stashes_in_a_submodule_are_not_lost）
    let t = tempfile::tempdir().unwrap();
    let root = repo_pinning_lib(t.path(), |lib| {
        sh(lib, &["checkout", "-q", "-b", "release"]);
        sh(lib, &["commit", "-q", "--allow-empty", "-m", "R"]);
        sh(lib, &["tag", "v1"]);
        sh(lib, &["checkout", "-q", "main"]);
        sh(lib, &["branch", "-q", "-D", "release"]);
        sh(lib, &["rev-parse", "v1"])
    });
    let wt = t.path().join("wt");
    git().add_worktree(&root, &wt, "asterism/tag", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    let s = git().status(&root, Some(&wt), "asterism/tag").unwrap();
    assert_eq!((s.uncommitted, s.unpushed, s.submodule_unpushed, s.submodule_unknown), (0, 0, 1, 0));
    assert!(git().remove_worktree(&root, &wt, false, false).unwrap_err().contains("サブモジュール"));
    git().remove_worktree(&root, &wt, false, true).unwrap();
    assert!(!wt.exists());
}

#[test]
fn an_untouched_submodule_with_upstream_tags_outside_its_branches_is_counted_and_removed_after_the_warning() {
    // 上流に、どのブランチからも辿れないタグ（リリースの枝を消した後のタグなど）があるだけのもの。
    // 手元で打ったタグと見分けられないので数え、知らせたうえでなら消せる
    let t = tempfile::tempdir().unwrap();
    let root = repo_pinning_lib(t.path(), |lib| {
        sh(lib, &["checkout", "-q", "-b", "release"]);
        sh(lib, &["commit", "-q", "--allow-empty", "-m", "R"]);
        sh(lib, &["tag", "v1"]);
        sh(lib, &["checkout", "-q", "main"]);
        sh(lib, &["branch", "-q", "-D", "release"]);
        sh(lib, &["rev-parse", "HEAD"])
    });
    let wt = t.path().join("wt");
    git().add_worktree(&root, &wt, "asterism/upstream-tag", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    assert!(!sh(&wt.join("lib"), &["tag", "--list", "v1"]).is_empty(), "上流のタグを取ってきている");
    let s = git().status(&root, Some(&wt), "asterism/upstream-tag").unwrap();
    assert_eq!((s.uncommitted, s.unpushed, s.submodule_unpushed, s.submodule_unknown), (0, 0, 1, 0));
    assert!(git().remove_worktree(&root, &wt, false, false).unwrap_err().contains("サブモジュール"));
    git().remove_worktree(&root, &wt, false, true).unwrap();
    assert!(!wt.exists());
}

#[test]
fn local_tags_and_stashes_in_a_submodule_are_not_lost() {
    // サブモジュールの中でコミットしてタグを打ったもの（npm version など）と、stash だけがあるもの
    let t = tempfile::tempdir().unwrap();
    let root = repo_pinning_lib(t.path(), |lib| sh(lib, &["rev-parse", "HEAD"]));
    let wt = t.path().join("wt");
    git().add_worktree(&root, &wt, "asterism/local-tag", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    let lib = wt.join("lib");
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "bump"]);
    sh(&lib, &["tag", "v9"]);
    let s = git().status(&root, Some(&wt), "asterism/local-tag").unwrap();
    assert_eq!(s.submodule_unpushed, 1, "手元のタグが指すコミットも失われるものに数える");
    assert!(git().remove_worktree(&root, &wt, true, false).unwrap_err().contains("サブモジュール"));
    // 親で submodule update したように HEAD が固定の版に戻っても、タグだけが指すコミットを数え続ける
    sh(&lib, &["-c", "advice.detachedHead=false", "checkout", "-q", "HEAD~1"]);
    let s = git().status(&root, Some(&wt), "asterism/local-tag").unwrap();
    assert_eq!(s.submodule_unpushed, 1, "HEAD が離れた後も、手元のタグが指すコミットを数える");
    assert!(git().remove_worktree(&root, &wt, true, false).unwrap_err().contains("サブモジュール"));

    sh(&lib, &["tag", "-d", "v9"]);
    std::fs::write(lib.join("wip.txt"), "x").unwrap();
    sh(&lib, &["add", "wip.txt"]);
    sh(&lib, &["stash", "-q"]);
    let s = git().status(&root, Some(&wt), "asterism/local-tag").unwrap();
    assert!(s.submodule_unpushed > 0, "stash も失われるものに数える");
    assert!(wt.exists());
}

/// サブモジュールの中でコミットしてタグを打ち、HEAD を固定の版より前（A）に移したワークツリー（タグだけがそのコミットを指す）
fn worktree_with_a_local_tag_only(t: &Path, branch: &str, before: impl FnOnce(&Path)) -> std::path::PathBuf {
    let root = repo_pinning_lib(t, |lib| sh(lib, &["rev-parse", "HEAD"]));
    let wt = t.join("wt");
    git().add_worktree(&root, &wt, branch, "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    let lib = wt.join("lib");
    before(&lib);
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "bump"]);
    sh(&lib, &["tag", "v9"]);
    sh(&lib, &["-c", "advice.detachedHead=false", "checkout", "-q", "HEAD~2"]);
    root
}

/// reflog を最初から持たないサブモジュール（core.logAllRefUpdates=false の環境）
fn without_reflog(lib: &Path) {
    sh(lib, &["config", "core.logAllRefUpdates", "false"]);
    fs::remove_dir_all(Path::new(&sh(lib, &["rev-parse", "--absolute-git-dir"])).join("logs")).unwrap();
}

#[test]
fn a_local_tag_in_a_submodule_without_a_reflog_is_still_counted() {
    // reflog が無いと、タグが手元で打ったものか取ってきたものか分からないので、失われるものに数える
    let t = tempfile::tempdir().unwrap();
    let root = worktree_with_a_local_tag_only(t.path(), "asterism/no-reflog", without_reflog);
    let wt = t.path().join("wt");
    let lib = wt.join("lib");
    assert!(
        sh(&lib, &["rev-list", "--reflog", "--not", "--remotes", "--"]).is_empty(),
        "HEAD が通ったことは分からない"
    );
    let s = git().status(&root, Some(&wt), "asterism/no-reflog").unwrap();
    assert_eq!((s.submodule_unpushed, s.submodule_unknown), (1, 0));
    assert!(git().remove_worktree(&root, &wt, true, false).unwrap_err().contains("サブモジュール"));
}

#[test]
fn a_local_tag_in_a_submodule_is_counted_after_its_reflog_entries_expire() {
    // reflog の期限が切れて全部消えたもの
    let t = tempfile::tempdir().unwrap();
    let root = worktree_with_a_local_tag_only(t.path(), "asterism/expired", |_| {});
    let wt = t.path().join("wt");
    sh(&wt.join("lib"), &["reflog", "expire", "--expire=now", "--all"]);
    let s = git().status(&root, Some(&wt), "asterism/expired").unwrap();
    assert_eq!((s.submodule_unpushed, s.submodule_unknown), (1, 0), "全部消えた");
}

#[test]
fn a_local_tag_in_a_submodule_is_counted_when_its_reflog_has_a_gap() {
    // タグのコミットに出入りした記録だけが消え、間が途切れたもの（A に移ってから main（B）に戻る）
    let t = tempfile::tempdir().unwrap();
    let root = worktree_with_a_local_tag_only(t.path(), "asterism/gap", |_| {});
    let wt = t.path().join("wt");
    let lib = wt.join("lib");
    sh(&lib, &["checkout", "-q", "main"]);
    sh(&lib, &["reflog", "delete", "HEAD@{1}"]);
    sh(&lib, &["reflog", "delete", "HEAD@{1}"]);
    assert!(
        sh(&lib, &["rev-list", "--reflog", "--not", "--remotes", "--"]).is_empty(),
        "タグのコミットを通った記録が無い"
    );
    let s = git().status(&root, Some(&wt), "asterism/gap").unwrap();
    assert_eq!((s.submodule_unpushed, s.submodule_unknown), (1, 0), "途中が消えた");
}

#[test]
fn a_local_tag_in_a_submodule_is_counted_after_unreachable_reflog_entries_expire() {
    // 固定先 A → コミット X を amend した T にタグ → T を amend した Y → A に戻ったあと、辿れない記録の期限
    // （gc.reflogExpireUnreachable）が切れたもの。X・Y を含む記録だけが消え、残る記録は途切れずにつながる
    let t = tempfile::tempdir().unwrap();
    let root = repo_pinning_lib(t.path(), |lib| sh(lib, &["rev-parse", "HEAD~1"]));
    let wt = t.path().join("wt");
    git().add_worktree(&root, &wt, "asterism/unreachable", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    let lib = wt.join("lib");
    sh(&lib, &["commit", "-q", "--allow-empty", "-m", "bump"]);
    sh(&lib, &["commit", "-q", "--amend", "--allow-empty", "-m", "bump2"]);
    sh(&lib, &["tag", "v9"]);
    sh(&lib, &["commit", "-q", "--amend", "--allow-empty", "-m", "bump3"]);
    sh(&lib, &["-c", "advice.detachedHead=false", "checkout", "-q", "HEAD~1"]);
    sh(&lib, &["reflog", "expire", "--expire-unreachable=now", "--all"]);
    assert_eq!(
        sh(&lib, &["reflog", "show", "--format=%gs", "HEAD"]).lines().count(),
        2,
        "clone と A への checkout だけが残る"
    );
    let s = git().status(&root, Some(&wt), "asterism/unreachable").unwrap();
    assert_eq!((s.submodule_unpushed, s.submodule_unknown), (1, 0));
}

#[test]
fn tags_on_commits_from_the_remote_are_not_counted_even_without_a_reflog() {
    // reflog が無くても、リモートのブランチから辿れるコミットに打ったタグでは知らせない（毎回知らせないように）
    let t = tempfile::tempdir().unwrap();
    let root = repo_pinning_lib(t.path(), |lib| sh(lib, &["rev-parse", "HEAD~1"]));
    let wt = t.path().join("wt");
    git().add_worktree(&root, &wt, "asterism/remote-tag", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    let lib = wt.join("lib");
    without_reflog(&lib);
    sh(&lib, &["tag", "v0"]);
    sh(&lib, &["tag", "v1", "origin/main"]);
    let s = git().status(&root, Some(&wt), "asterism/remote-tag").unwrap();
    assert_eq!((s.uncommitted, s.submodule_unpushed, s.submodule_unknown), (0, 0, 0));
    git().remove_worktree(&root, &wt, false, false).unwrap();
    assert!(!wt.exists());
}

#[test]
fn an_untouched_shallow_submodule_pinned_to_an_older_commit_does_not_block_removal() {
    // shallow（--depth 1）で初期化し、先端でないコミット（A）に固定したもの
    let t = tempfile::tempdir().unwrap();
    let root = repo_pinning_lib(t.path(), |lib| sh(lib, &["rev-parse", "HEAD~1"]));
    let wt = t.path().join("wt");
    git().add_worktree(&root, &wt, "asterism/shallow", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init", "--depth", "1"]);
    assert_eq!(sh(&wt.join("lib"), &["rev-parse", "--is-shallow-repository"]), "true");
    let s = git().status(&root, Some(&wt), "asterism/shallow").unwrap();
    assert_eq!((s.uncommitted, s.unpushed, s.submodule_unpushed, s.submodule_unknown), (0, 0, 0, 0));

    // その shallow のサブモジュールの中でコミットしたら、それだけを数える（親は gitlink の変更 ` M lib` を数える）
    sh(&wt.join("lib"), &["commit", "-q", "--allow-empty", "-m", "local"]);
    let s = git().status(&root, Some(&wt), "asterism/shallow").unwrap();
    assert_eq!((s.uncommitted, s.unpushed, s.submodule_unpushed), (1, 0, 1));
    // 画面は ` M lib` で force にするが、それだけではサブモジュールのコミットを消さない
    assert!(git().remove_worktree(&root, &wt, true, false).unwrap_err().contains("サブモジュール"));
    assert!(wt.exists());
    git().remove_worktree(&root, &wt, true, true).unwrap();
    assert!(!wt.exists());
}

#[test]
fn commits_made_in_a_submodule_are_counted_on_a_detached_head_and_on_a_branch() {
    let t = tempfile::tempdir().unwrap();
    let root = repo_pinning_lib(t.path(), |lib| sh(lib, &["rev-parse", "HEAD"]));
    let wt = t.path().join("wt");
    git().add_worktree(&root, &wt, "asterism/sub", "HEAD").unwrap();
    sh(&wt, &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init"]);
    let s = git().status(&root, Some(&wt), "asterism/sub").unwrap();
    assert_eq!((s.unpushed, s.submodule_unpushed), (0, 0), "手つかず");
    // detached HEAD のまま 1 件、ブランチを切って 1 件
    sh(&wt.join("lib"), &["commit", "-q", "--allow-empty", "-m", "detached"]);
    sh(&wt.join("lib"), &["checkout", "-q", "-b", "work"]);
    sh(&wt.join("lib"), &["commit", "-q", "--allow-empty", "-m", "on branch"]);
    // 親で gitlink をコミットしても、サブモジュールのコミットは数えたまま
    sh(&wt, &["add", "lib"]);
    sh(&wt, &["commit", "-q", "-m", "bump lib"]);
    let s = git().status(&root, Some(&wt), "asterism/sub").unwrap();
    assert_eq!(
        (s.uncommitted, s.unpushed, s.submodule_unpushed),
        (0, 1, 2),
        "親のコミット 1 件と、サブモジュールのコミット 2 件"
    );
    assert!(git().remove_worktree(&root, &wt, false, false).unwrap_err().contains("サブモジュール"));

    // 親のブランチを push しても（ほかのブランチから辿れても）、サブモジュールのコミットはこのワークツリーにしか無い
    let remote = t.path().join("remote.git");
    sh(t.path(), &["init", "-q", "--bare", remote.to_str().unwrap()]);
    sh(&wt, &["push", "-q", remote.to_str().unwrap(), "asterism/sub:refs/heads/asterism/sub"]);
    sh(&wt, &["fetch", "-q", remote.to_str().unwrap(), "+refs/heads/*:refs/remotes/origin/*"]);
    sh(&wt, &["branch", "-q", "keep"]);
    let s = git().status(&root, Some(&wt), "asterism/sub").unwrap();
    assert_eq!((s.unpushed, s.submodule_unpushed), (0, 2));
    assert!(git().remove_worktree(&root, &wt, false, false).unwrap_err().contains("サブモジュール"));
}
