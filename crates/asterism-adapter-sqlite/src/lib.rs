//! SQLite の adapter。責務の crate の保存の port（今は asterism-task の `TaskRepository`）を実装する（DESIGN §2「永続化」）。

mod schema;
pub mod task_repository;
