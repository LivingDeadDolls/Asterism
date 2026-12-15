use std::collections::BTreeSet;

use asterism_kernel::{
    event::{Cleanup, Event, TaskSummary},
    id::TaskId,
};
use serde::Serialize;

use crate::slug::{slugify, unique_slug};

/// タスクの一覧・並び順・対応済み。状態はメモリだけ（保存は P1）。
#[derive(Debug, Default, Clone)]
pub struct TaskBoard {
    tasks: Vec<TaskSummary>,
    done: BTreeSet<TaskId>,
}

/// 一覧に出すタスク 1 件。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaskView {
    #[serde(flatten)]
    pub task: TaskSummary,
    pub done: bool,
}

/// 対象のタスクが見つからない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownTask(pub TaskId);

impl TaskBoard {
    /// 保存した一覧（順番が並び順）から組み立てる。
    pub fn from_list(list: Vec<TaskView>) -> Self {
        let done = list.iter().filter(|v| v.done).map(|v| v.task.id.clone()).collect();
        Self { tasks: list.into_iter().map(|v| v.task).collect(), done }
    }

    pub fn list(&self) -> Vec<TaskView> {
        self.tasks.iter().map(|t| TaskView { task: t.clone(), done: self.done.contains(&t.id) }).collect()
    }

    fn find(&self, id: &TaskId) -> Result<usize, UnknownTask> {
        self.tasks.iter().position(|t| &t.id == id).ok_or_else(|| UnknownTask(id.clone()))
    }

    /// 知らないタスクだけを末尾に足す。同じものを何度渡しても、並び順と対応済みは変わらない。
    pub fn seed(&mut self, tasks: Vec<TaskSummary>) -> Vec<Event> {
        let mut events = vec![];
        for t in tasks {
            if self.find(&t.id).is_err() {
                self.tasks.push(t.clone());
                events.push(Event::TaskAdded { task: t });
            }
        }
        events
    }

    /// プロジェクトに新しいタスクを足す。ID は `<プロジェクト>/<slug>`。
    /// `slug` を渡せばそれを元にする（重なれば番号を付ける）。渡さなければタスク名から作る。
    pub fn add(&mut self, project: &str, title: &str, slug: Option<&str>) -> (TaskSummary, Event) {
        let prefix = format!("{project}/");
        let taken: Vec<&str> = self.tasks.iter().filter_map(|t| t.id.as_str().strip_prefix(&prefix)).collect();
        let base = slug.map_or_else(|| slugify(title), str::to_string);
        let slug = unique_slug(if base.is_empty() { "task" } else { &base }, &taken);
        let task =
            TaskSummary { id: TaskId(format!("{project}/{slug}")), project: project.into(), title: title.into() };
        self.tasks.push(task.clone());
        (task.clone(), Event::TaskAdded { task })
    }

    pub fn mark_done(&mut self, id: &TaskId, cleanup: Cleanup) -> Result<Event, UnknownTask> {
        self.find(id)?;
        self.done.insert(id.clone());
        Ok(Event::TaskMarkedDone { task: id.clone(), cleanup })
    }

    pub fn reopen(&mut self, id: &TaskId) -> Result<Event, UnknownTask> {
        self.find(id)?;
        self.done.remove(id);
        Ok(Event::TaskReopened { task: id.clone() })
    }

    /// `id` を `to` の位置へ動かす（下へ動かすときは `to` の後ろ、上へは前に入る）。同じなら何もしない。
    pub fn move_task(&mut self, id: &TaskId, to: &TaskId) -> Result<Option<Event>, UnknownTask> {
        let from = self.find(id)?;
        let target = self.find(to)?;
        if from == target {
            return Ok(None);
        }
        let item = self.tasks.remove(from);
        let at = self.find(to)? + usize::from(from < target);
        self.tasks.insert(at, item);
        Ok(Some(Event::TaskOrderChanged { order: self.tasks.iter().map(|t| t.id.clone()).collect() }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(id: &str) -> TaskSummary {
        let (project, _) = id.split_once('/').unwrap();
        TaskSummary { id: TaskId(id.into()), project: project.into(), title: id.into() }
    }

    fn ids(b: &TaskBoard) -> Vec<String> {
        b.list().into_iter().map(|v| v.task.id.0).collect()
    }

    #[test]
    fn seeding_twice_keeps_order_and_done() {
        let mut b = TaskBoard::default();
        assert_eq!(b.seed(vec![t("web/a"), t("web/b")]).len(), 2);
        b.move_task(&TaskId("web/b".into()), &TaskId("web/a".into())).unwrap();
        b.mark_done(&TaskId("web/a".into()), Cleanup::None).unwrap();
        assert!(b.seed(vec![t("web/a"), t("web/b"), t("web/c")]).len() == 1);
        assert_eq!(ids(&b), ["web/b", "web/a", "web/c"]);
        assert!(b.list()[1].done);
    }

    #[test]
    fn add_makes_a_unique_slug_per_project() {
        let mut b = TaskBoard::default();
        assert_eq!(b.add("web", "Fix login", None).0.id.0, "web/fix-login");
        assert_eq!(b.add("web", "Fix login", None).0.id.0, "web/fix-login-2");
        assert_eq!(b.add("cli", "Fix login", None).0.id.0, "cli/fix-login");
        assert_eq!(b.add("web", "日本語だけ", None).0.id.0, "web/task");
    }

    #[test]
    fn done_and_reopen_emit_events() {
        let mut b = TaskBoard::default();
        b.seed(vec![t("web/a")]);
        let id = TaskId("web/a".into());
        assert_eq!(
            b.mark_done(&id, Cleanup::Worktree),
            Ok(Event::TaskMarkedDone { task: id.clone(), cleanup: Cleanup::Worktree })
        );
        assert_eq!(b.reopen(&id), Ok(Event::TaskReopened { task: id.clone() }));
        assert!(!b.list()[0].done);
        assert_eq!(b.mark_done(&TaskId("web/x".into()), Cleanup::None), Err(UnknownTask(TaskId("web/x".into()))));
    }

    #[test]
    fn move_follows_the_ui_rule() {
        let mut b = TaskBoard::default();
        b.seed(vec![t("p/a"), t("p/b"), t("p/c")]);
        let id = |s: &str| TaskId(format!("p/{s}"));
        b.move_task(&id("a"), &id("c")).unwrap();
        assert_eq!(ids(&b), ["p/b", "p/c", "p/a"], "下へは後ろに入る");
        b.move_task(&id("a"), &id("b")).unwrap();
        assert_eq!(ids(&b), ["p/a", "p/b", "p/c"], "上へは前に入る");
        assert_eq!(b.move_task(&id("a"), &id("a")), Ok(None));
    }
}
