//! SQLite の adapter。責務の crate の保存の port を実装する（DESIGN §2「永続化」）: asterism-task の `TaskRepository`（タスク・プロジェクト・配置）、asterism-session の `SessionLog`（会話の記録。追記だけ）、asterism-worktree の `RecordStore`（タスクとワークツリーの対応）。

mod schema;
pub mod session_log;
pub mod task_repository;
pub mod worktree_store;
