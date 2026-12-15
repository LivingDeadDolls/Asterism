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
}
