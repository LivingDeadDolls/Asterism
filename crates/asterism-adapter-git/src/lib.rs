//! git の adapter。`git` コマンドを呼んで、asterism-worktree の port（`Git`）と asterism-scm の port（`ScmGit`・`TreeFiles`）を実装する。
//! asterism-scm のコミットのメッセージを作るコマンドを動かす口（`CommandRunner`）も、ここで実装する（`shell`）。

pub mod cli;
pub mod exclude;
pub mod files;
pub mod scm;
pub mod setup;
pub mod shell;
pub mod worktree;
