//! ソース管理: ワークツリーのベースに対する差分・状態・コミット・push（DESIGN §3.1 の責務の crate。I/O なし）。
//! git は port（`git::ScmGit`）越しに呼ぶ。実装は asterism-adapter-git。

pub mod commands;
pub mod commit_message;
pub mod conflicts;
pub mod files;
pub mod git;
pub mod parse;
