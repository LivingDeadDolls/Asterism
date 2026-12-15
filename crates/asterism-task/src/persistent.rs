use asterism_kernel::{
    error::{CommandError, ErrorCode},
    event::Event,
};
use serde_json::Value;

use crate::{
    board::TaskBoard,
    commands,
    repository::{RepositoryError, TaskRepository},
};

/// 保存先つきの TaskBoard。コマンドは写しに当て、保存できてから入れ替える（保存に失敗したらメモリも元のまま）。
pub struct PersistentBoard {
    board: TaskBoard,
    repo: Option<Box<dyn TaskRepository>>,
}

impl PersistentBoard {
    /// 保存しない（メモリだけ）。
    pub fn in_memory() -> Self {
        Self { board: TaskBoard::default(), repo: None }
    }

    /// 保存先から読み込んで始める。
    pub fn open(repo: Box<dyn TaskRepository>) -> Result<Self, RepositoryError> {
        let board = TaskBoard::from_list(repo.load()?);
        Ok(Self { board, repo: Some(repo) })
    }

    /// コマンドを実行する。状態が変わった（イベントが出た）ときだけ保存する（起動のたびの task.seed で書かないように）。
    // shortcut: 毎回、一覧を丸ごと書く。タスクが数千件になって遅くなったら、変わった行だけを書く
    pub fn run(&mut self, id: &str, args: Value) -> Result<(Value, Vec<Event>), CommandError> {
        let mut next = self.board.clone();
        let (value, events) = commands::run(&mut next, id, args)?;
        if let (false, Some(repo)) = (events.is_empty(), &self.repo) {
            repo.save(&next.list())
                .map_err(|e| CommandError::new(ErrorCode::Failed, format!("タスクの状態を保存できない: {e}")))?;
        }
        self.board = next;
        Ok((value, events))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use super::*;
    use crate::board::TaskView;

    /// 書いたものを覚える保存先。`fail` なら保存に失敗する。
    #[derive(Clone, Default)]
    struct Memory {
        saved: Arc<Mutex<Vec<Vec<TaskView>>>>,
        fail: bool,
    }

    impl TaskRepository for Memory {
        fn load(&self) -> Result<Vec<TaskView>, RepositoryError> {
            Ok(self.saved.lock().map_err(|_| RepositoryError("lock".into()))?.last().cloned().unwrap_or_default())
        }
        fn save(&self, tasks: &[TaskView]) -> Result<(), RepositoryError> {
            if self.fail {
                return Err(RepositoryError("ディスクがいっぱい".into()));
            }
            self.saved.lock().map_err(|_| RepositoryError("lock".into()))?.push(tasks.to_vec());
            Ok(())
        }
    }

    fn seed(b: &mut PersistentBoard) -> Result<(Value, Vec<Event>), CommandError> {
        b.run("task.seed", json!({"tasks": [{"id": "p/a", "project": "p", "title": "a"}, {"id": "p/b", "project": "p", "title": "b"}]}))
    }

    #[test]
    fn changes_are_saved_and_reloaded_but_unchanged_seeds_are_not_written() {
        let mem = Memory::default();
        let mut b = PersistentBoard::open(Box::new(mem.clone())).unwrap();
        seed(&mut b).unwrap();
        b.run("task.move", json!({"task": "p/b", "to": "p/a"})).unwrap();
        b.run("task.markDone", json!({"task": "p/a"})).unwrap();
        let writes = mem.saved.lock().unwrap().len();
        seed(&mut b).unwrap();
        b.run("task.list", json!({})).unwrap();
        assert_eq!(mem.saved.lock().unwrap().len(), writes, "何も変わらない seed と一覧では書かない");

        let mut again = PersistentBoard::open(Box::new(mem.clone())).unwrap();
        seed(&mut again).unwrap();
        let (list, _) = again.run("task.list", json!({})).unwrap();
        assert_eq!(
            list,
            json!([{"id": "p/b", "project": "p", "title": "b", "done": false}, {"id": "p/a", "project": "p", "title": "a", "done": true}])
        );
    }

    #[test]
    fn a_failed_save_leaves_memory_and_events_untouched() {
        let mut b = PersistentBoard::open(Box::new(Memory { fail: true, ..Default::default() })).unwrap();
        let err = seed(&mut b).unwrap_err();
        assert_eq!(err.code, ErrorCode::Failed);
        assert!(err.message.contains("ディスクがいっぱい"), "{}", err.message);
        let (list, events) = b.run("task.list", json!({})).unwrap();
        assert_eq!((list, events), (json!([]), vec![]));
    }
}
