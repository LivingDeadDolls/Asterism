use crate::state::StateRows;

/// タスクとプロジェクトの保存先（port）。実装は adapter の crate（asterism-adapter-sqlite）に置く（DESIGN §3.2 の 3）。
/// 状態を丸ごと読み書きする（書くときは 1 つのトランザクションで、途中で失敗したら前の内容のまま）。
pub trait TaskRepository: Send {
    fn load(&self) -> Result<StateRows, RepositoryError>;
    fn save(&self, state: &StateRows) -> Result<(), RepositoryError>;
}

/// 保存先の誤り（人が読める文）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryError(pub String);

impl std::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
