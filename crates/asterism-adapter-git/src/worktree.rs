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
        let mut report = run_setup(root, path, setup);
        // コピーとリンクしたものは、git に無視させる（「全部コミット」で拾わないように。`node_modules/` は symlink に当たらない）
        let made: Vec<&String> = report.copied.iter().chain(&report.linked).collect();
        if !made.is_empty()
            && let Err(e) = self.exclude(path, &made)
            && report.error.is_none()
        {
            report.error = Some(format!("コピー・リンクしたものを git に無視させられません: {e}"));
        }
        report
    }
}

impl GitCli {
    /// リポジトリの `info/exclude`（コミットしない、手元だけの無視の一覧。ワークツリーで共有）に、まだ無ければ足す。
    fn exclude(&self, worktree: &Path, rels: &[&String]) -> Result<(), String> {
        let file = self.run(worktree, &["rev-parse", "--path-format=absolute", "--git-path", "info/exclude"])?;
        let file = Path::new(&file);
        let old = std::fs::read_to_string(file).unwrap_or_default();
        let lines: Vec<String> = rels
            .iter()
            .map(|r| format!("/{}", r.trim_start_matches("./")))
            .filter(|l| !old.lines().any(|o| o == l))
            .collect();
        if lines.is_empty() {
            return Ok(());
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let sep = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
        let text = format!("{old}{sep}# Asterism の worktree.setup がコピー・リンクしたもの\n{}\n", lines.join("\n"));
        std::fs::write(file, text).map_err(|e| e.to_string())
    }
}
