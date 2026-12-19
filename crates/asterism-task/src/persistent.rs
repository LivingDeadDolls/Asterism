use asterism_kernel::{
    error::{CommandError, ErrorCode},
    event::Event,
};
use serde_json::Value;

use crate::{
    commands,
    repository::{RepositoryError, TaskRepository},
    state::State,
};

/// 保存先つきの状態（タスクとプロジェクト）。コマンドは写しに当て、保存できてから入れ替える（保存に失敗したらメモリも元のまま）。
pub struct PersistentBoard {
    state: State,
    repo: Option<Box<dyn TaskRepository>>,
}

impl PersistentBoard {
    /// 保存しない（メモリだけ）。
    pub fn in_memory() -> Self {
        Self { state: State::default(), repo: None }
    }

    /// 保存先から読み込んで始める。
    pub fn open(repo: Box<dyn TaskRepository>) -> Result<Self, RepositoryError> {
        let state = State::from_rows(repo.load()?);
        Ok(Self { state, repo: Some(repo) })
    }

    /// 新しいタスクに使い回さない ID を足す（保存はしない）
    pub fn retire(&mut self, ids: impl IntoIterator<Item = asterism_kernel::id::TaskId>) {
        self.state.tasks.retire(ids);
    }

    /// コマンドを実行する。状態が変わったときだけ保存する（起動のたびの seed で書かないように。
    /// プロジェクトの変更はイベントを出さないので、イベントではなく前後の状態を比べる）。
    // shortcut: 毎回、全体を丸ごと書く。タスクが数千件になって遅くなったら、変わった行だけを書く
    pub fn run(&mut self, id: &str, args: Value) -> Result<(Value, Vec<Event>), CommandError> {
        let mut next = self.state.clone();
        let (value, events) = commands::run(&mut next, id, args)?;
        if let (true, Some(repo)) = (next != self.state, &self.repo) {
            repo.save(&next.rows())
                .map_err(|e| CommandError::new(ErrorCode::Failed, format!("状態を保存できません: {e}")))?;
        }
        self.state = next;
        Ok((value, events))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use super::*;
    use crate::state::StateRows;

    /// 書いたものを覚える保存先。`fail` なら保存に失敗する。
    #[derive(Clone, Default)]
    struct Memory {
        saved: Arc<Mutex<Vec<StateRows>>>,
        fail: bool,
    }

    impl TaskRepository for Memory {
        fn load(&self) -> Result<StateRows, RepositoryError> {
            Ok(self.saved.lock().map_err(|_| RepositoryError("lock".into()))?.last().cloned().unwrap_or_default())
        }
        fn save(&self, state: &StateRows) -> Result<(), RepositoryError> {
            if self.fail {
                return Err(RepositoryError("ディスクがいっぱい".into()));
            }
            self.saved.lock().map_err(|_| RepositoryError("lock".into()))?.push(state.clone());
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
    fn project_changes_are_saved_and_announced_and_unchanged_seeds_are_not_written() {
        let mem = Memory::default();
        let mut b = PersistentBoard::open(Box::new(mem.clone())).unwrap();
        let demo = json!({"projects": [{"name": "web-app", "root": "/d/web-app"}, {"name": "cli-tool", "root": "/d/cli-tool"}]});
        b.run("project.seed", demo.clone()).unwrap();
        let (_, events) = b.run("project.add", json!({"root": "/w/extra"})).unwrap();
        assert_eq!(events, vec![Event::ProjectsChanged], "一覧が変わったら知らせる");
        b.run("project.remove", json!({"project": "cli-tool"})).unwrap();
        let writes = mem.saved.lock().unwrap().len();
        assert_eq!(writes, 3);
        let (_, quiet) = b.run("project.seed", demo.clone()).unwrap();
        assert!(quiet.is_empty(), "何も足さない seed では知らせない");
        assert_eq!(mem.saved.lock().unwrap().len(), writes, "変わらない seed では書かない");

        let mut again = PersistentBoard::open(Box::new(mem.clone())).unwrap();
        again.run("project.seed", demo).unwrap();
        let (list, _) = again.run("project.list", json!({})).unwrap();
        assert_eq!(list, json!([{"name": "web-app", "root": "/d/web-app"}, {"name": "extra", "root": "/w/extra"}]));
    }

    #[test]
    fn removed_task_ids_are_not_reused_after_reopening() {
        let mem = Memory::default();
        let mut b = PersistentBoard::open(Box::new(mem.clone())).unwrap();
        b.run("project.add", json!({"root": "/w/web-app"})).unwrap();
        let add = |b: &mut PersistentBoard| b.run("task.add", json!({"project": "web-app", "title": "Fix"})).unwrap().0;
        assert_eq!(add(&mut b)["id"], "web-app/fix");
        b.run("task.remove", json!({"task": "web-app/fix"})).unwrap();
        let mut again = PersistentBoard::open(Box::new(mem.clone())).unwrap();
        assert_eq!(add(&mut again)["id"], "web-app/fix-2", "消したタスクの ID（設定・配置が結び付く）を使い回さない");

        // 前の版の保存（消した ID の記録が無い）: 一覧に無いタスクの配置が残っていれば、その ID も使い回さない
        let mut rows = mem.saved.lock().unwrap().last().cloned().unwrap();
        rows.retired.clear();
        rows.layouts.insert("web-app/old".into(), json!({"grid": 1}));
        rows.layouts.insert("web-app/@repo".into(), json!({"grid": 1}));
        let old = Memory { saved: Arc::new(Mutex::new(vec![rows])), fail: false };
        let mut b = PersistentBoard::open(Box::new(old)).unwrap();
        let (v, _) = b.run("task.add", json!({"project": "web-app", "title": "x", "slug": "old"})).unwrap();
        assert_eq!(v["id"], "web-app/old-2");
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
