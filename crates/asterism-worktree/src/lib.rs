//! ワークツリーとブランチの作成・状態・片付け（DESIGN §3.1 の asterism-worktree）。git は port（`git::Git`）越しに呼ぶ。

pub mod commands;
pub mod git;
pub mod records;
pub mod service;
