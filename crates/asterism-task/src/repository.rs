use crate::board::TaskView;

/// タスクの保存先（port）。実装は adapter の crate（asterism-adapter-sqlite）に置く（DESIGN §3.2 の 3）。
/// 並び（順番が並び順）と対応済みを丸ごと読み書きする。
pub trait TaskRepository: Send {
    fn load(&self) -> Result<Vec<TaskView>, RepositoryError>;
    fn save(&self, tasks: &[TaskView]) -> Result<(), RepositoryError>;
}

/// 保存先の誤り（人が読める文）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryError(pub String);

impl std::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
