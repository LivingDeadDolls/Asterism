//! git の adapter。`git` コマンドを呼んで、asterism-worktree の port（`Git`）と asterism-scm の port（`ScmGit`）を実装する。

pub mod cli;
pub mod exclude;
pub mod scm;
pub mod setup;
pub mod worktree;
