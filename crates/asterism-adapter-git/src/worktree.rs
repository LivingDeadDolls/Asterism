//! `asterism_worktree::git::Git` の実装（ワークツリーとブランチ）。

use std::path::Path;

use asterism_worktree::git::{Base, Git, Setup, SetupReport, WorktreeStatus};

use crate::{cli::GitCli, setup::run_setup};

impl Git for GitCli {
    fn add_worktree(&self, root: &Path, path: &Path, branch: &str, base: &str) -> Result<Base, String> {
        let root = self.check_top(root)?;
        if path.exists() {
            return Err(format!("{} はもうあります", path.display()));
        }
        let path_s = path.to_string_lossy();
        // 分岐元: 指定の ref → 今の HEAD → コミットが無ければ空のブランチ（--orphan）
        let resolved = if self.has_commit(&root, base) {
            Base::Ref { name: base.to_string() }
        } else if self.has_commit(&root, "HEAD") {
            Base::Head { commit: self.run(&root, &["rev-parse", "HEAD"])? }
        } else {
            Base::Orphan
        };
        let args: Vec<&str> = match &resolved {
            Base::Ref { name } => vec!["worktree", "add", "-b", branch, &path_s, name],
            Base::Head { commit } => vec!["worktree", "add", "-b", branch, &path_s, commit],
            Base::Orphan => vec!["worktree", "add", "--orphan", "-b", branch, &path_s],
        };
        self.run(&root, &args).map_err(|e| match resolved {
            // --orphan は git 2.42 から
            Base::Orphan => {
                format!("{e}（コミットが 1 つも無いリポジトリでは空のブランチを作ります。git 2.42 以降が要ります）")
            }
            _ => e,
        })?;
        Ok(resolved)
    }

    fn status(&self, root: &Path, path: Option<&Path>, branch: &str) -> Result<WorktreeStatus, String> {
        let root = self.check_top(root)?;
        let head = format!("refs/heads/{branch}");
        let branch_exists = self.has_commit(&root, &head);
        let worktree = path.filter(|p| self.check_top(p).is_ok());
        let uncommitted = match worktree {
            Some(p) => self.run(p, &["status", "--porcelain"])?.lines().filter(|l| !l.is_empty()).count(),
            None => 0,
        };
        // このブランチにしかないコミット（ほかのローカルブランチにもリモートにも無いもの）。ブランチを消すと失われる数
        let unpushed = if branch_exists {
            // --branches に付ける --exclude は refs/heads/ を除いた名前で書く（git rev-list の決まり）
            let exclude = format!("--exclude={branch}");
            let count =
                self.run(&root, &["rev-list", "--count", &head, "--not", &exclude, "--branches", "--remotes"])?;
            count.parse().map_err(|_| format!("git rev-list の出力を読めません: {count}"))?
        } else {
            0
        };
        Ok(WorktreeStatus { uncommitted, unpushed, worktree_exists: worktree.is_some(), branch_exists })
    }

    fn remove_worktree(&self, root: &Path, path: &Path, force: bool) -> Result<(), String> {
        let root = self.check_top(root)?;
        let path_s = path.to_string_lossy();
        let mut args = vec!["worktree", "remove"];
        if force {
            args.push("--force");
        }
        args.push(&path_s);
        self.run(&root, &args).map(drop)
    }

    fn delete_branch(&self, root: &Path, branch: &str, force: bool) -> Result<(), String> {
        let root = self.check_top(root)?;
        self.run(&root, &["branch", if force { "-D" } else { "-d" }, branch]).map(drop)
    }

    fn setup(&self, root: &Path, path: &Path, setup: &Setup) -> SetupReport {
        run_setup(root, path, setup)
    }
}
