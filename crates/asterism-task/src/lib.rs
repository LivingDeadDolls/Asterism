//! タスク・並び順・対応済み（DESIGN §3.1）。I/O を持たない。状態はまずメモリだけ（保存は P1）。
//! 自分のコマンドを `commands::specs` と `commands::run` で差し出し、asterism-command には依存しない。

pub mod board;
pub mod commands;
pub mod slug;
