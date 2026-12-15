use std::{path::Path, process::Command};

/// フォルダが git の作業ツリーの中にあるか（リポジトリの直下でも、その下のフォルダでも true）。
/// git が入っていない・フォルダがない場合は false。
pub fn is_git_work_tree(root: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|out| out.status.success() && out.stdout.starts_with(b"true"))
}

/// 今のブランチ名（まだコミットがない main も含む）。ブランチでない（detached HEAD）なら短いコミット ID。
/// git でない・git が使えないときは None。
pub fn current_branch(root: &Path) -> Option<String> {
    let run = |args: &[&str]| {
        let out = Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (out.status.success() && !s.is_empty()).then_some(s)
    };
    run(&["symbolic-ref", "--short", "-q", "HEAD"]).or_else(|| run(&["rev-parse", "--short", "HEAD"]))
}

/// この PC で git コマンドが使えるか。
pub fn git_available() -> bool {
    Command::new("git").arg("--version").output().is_ok_and(|out| out.status.success())
}

/// フォルダで `git init` する（すでに git なら何もしない）。コミットはしない。
pub fn init_repo(root: &Path) -> Result<(), String> {
    if !root.is_absolute() || !root.is_dir() {
        return Err("フォルダが見つかりません".into());
    }
    if is_git_work_tree(root) {
        return Ok(());
    }
    let out = Command::new("git")
        .arg("init")
        .arg("-q")
        .arg(root)
        .output()
        .map_err(|e| format!("git を起動できません: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("git init に失敗しました: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

/// 空の最初のコミットを作る（すでにコミットがあれば何もしない）。名前やメールが git に設定されていないと失敗する。
pub fn initial_commit(root: &Path) -> Result<(), String> {
    let has_commit = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "-q", "--verify", "HEAD"])
        .output()
        .is_ok_and(|out| out.status.success());
    if has_commit {
        return Ok(());
    }
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["commit", "-q", "--allow-empty", "-m", "Initial commit"])
        .output()
        .map_err(|e| format!("git を起動できません: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "git init はできましたが、最初のコミットに失敗しました: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::is_git_work_tree;

    #[test]
    fn detects_git_and_plain_folders() {
        let dir = tempfile::tempdir().unwrap();
        let plain = dir.path().join("plain");
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&plain).unwrap();
        std::fs::create_dir_all(repo.join("sub")).unwrap();
        assert!(!is_git_work_tree(&plain));
        assert!(!is_git_work_tree(&dir.path().join("missing")));

        let ok = Command::new("git").arg("init").arg("-q").arg(&repo).status().is_ok_and(|s| s.success());
        if !ok {
            return; // git が入っていない環境では、判定の残りを確かめられない
        }
        assert!(is_git_work_tree(&repo));
        assert!(is_git_work_tree(&repo.join("sub")), "リポジトリの下のフォルダも git");
    }

    #[test]
    fn init_turns_a_plain_folder_into_git() {
        if !super::git_available() {
            return; // git が入っていない環境では確かめられない
        }
        let dir = tempfile::tempdir().unwrap();
        let plain = dir.path().join("plain");
        std::fs::create_dir(&plain).unwrap();
        super::init_repo(&plain).unwrap();
        assert!(is_git_work_tree(&plain));
        super::init_repo(&plain).unwrap(); // 2 回目は何もしない
        let branch = super::current_branch(&plain);
        assert!(branch.as_deref().is_some_and(|b| !b.is_empty()), "コミット前でもブランチ名が取れる: {branch:?}");
        assert_eq!(super::current_branch(&dir.path().join("missing")), None);
        assert!(super::init_repo(&dir.path().join("missing")).is_err());
        assert!(super::init_repo(std::path::Path::new("relative")).is_err());
    }

    #[test]
    fn initial_commit_makes_head_once() {
        if !super::git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        super::init_repo(repo).unwrap();
        let git = |args: &[&str]| Command::new("git").arg("-C").arg(repo).args(args).status().unwrap();
        // テストの環境に名前やメールが無くても通るよう、このリポジトリにだけ設定する
        git(&["config", "user.name", "test"]);
        git(&["config", "user.email", "test@example.com"]);
        super::initial_commit(repo).unwrap();
        super::initial_commit(repo).unwrap(); // 2 回目は何もしない
        let out = Command::new("git").arg("-C").arg(repo).args(["rev-list", "--count", "HEAD"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "1");
    }
}
