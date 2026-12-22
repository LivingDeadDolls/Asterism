//! タスク・並び順・対応済み（DESIGN §3.1）。I/O を持たない。保存は port（`repository::TaskRepository`）の向こう。
//! 自分のコマンドを `commands::specs` と `commands::run` で差し出し、asterism-command には依存しない。

pub mod board;
pub mod commands;
mod layout_commands;
pub mod persistent;
pub mod project;
mod project_commands;
pub mod repository;
mod slug;
pub mod state;
