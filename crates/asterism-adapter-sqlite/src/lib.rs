//! SQLite の adapter。責務の crate の保存の port を実装する（DESIGN §2「永続化」）: asterism-task の `TaskRepository`（タスク・プロジェクト・配置）と、asterism-session の `SessionLog`（会話の記録。追記だけ）。

mod schema;
pub mod session_log;
pub mod task_repository;
