use std::collections::{BTreeMap, BTreeSet};

use asterism_kernel::{
    event::{Cleanup, Event, TaskSummary},
    id::TaskId,
};
use serde::Serialize;
use serde_json::Value;

use crate::slug::{slugify, unique_slug};

/// タスクの一覧・並び順・対応済み・付帯情報。保存は `persistent::PersistentBoard` が port の向こうへ。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TaskBoard {
    tasks: Vec<TaskSummary>,
    done: BTreeSet<TaskId>,
    /// 画面の付帯情報（エージェント・起動の条件・Issue など）。core は中身を見ない
    meta: BTreeMap<TaskId, Value>,
    /// 新しいタスクに使い回さない ID（消したタスクと、会話の記録が残っているもの）。
    /// 同じ ID だと、作り直したタスクが前の会話・設定・タブの配置を引き継ぐため。
    /// 保存する（設定と配置は記録から分からない）。会話の記録が残っているものは、起動時にも記録から足す
    retired: BTreeSet<TaskId>,
}

/// 一覧に出すタスク 1 件。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaskView {
    #[serde(flatten)]
    pub task: TaskSummary,
    pub done: bool,
    /// 画面の付帯情報（JSON のオブジェクト）。ないときは出さない
    #[serde(skip_serializing_if = "Value::is_null")]
    pub meta: Value,
}

/// 対象のタスクが見つからない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownTask(pub TaskId);

impl TaskBoard {
    /// 保存した一覧（順番が並び順）から組み立てる。
    pub fn from_list(list: Vec<TaskView>) -> Self {
        let done = list.iter().filter(|v| v.done).map(|v| v.task.id.clone()).collect();
        let meta = list.iter().filter(|v| !v.meta.is_null()).map(|v| (v.task.id.clone(), v.meta.clone())).collect();
        Self { tasks: list.into_iter().map(|v| v.task).collect(), done, meta, retired: BTreeSet::new() }
    }

    pub fn list(&self) -> Vec<TaskView> {
        self.tasks
            .iter()
            .map(|t| TaskView {
                task: t.clone(),
                done: self.done.contains(&t.id),
                meta: self.meta.get(&t.id).cloned().unwrap_or(Value::Null),
            })
            .collect()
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
    /// `meta` は画面の付帯情報（null なら持たない）。
    pub fn add(&mut self, project: &str, title: &str, slug: Option<&str>, meta: Value) -> (TaskSummary, Event) {
        let prefix = format!("{project}/");
        let taken: Vec<&str> = (self.tasks.iter().map(|t| &t.id))
            .chain(&self.retired)
            .filter_map(|id| id.as_str().strip_prefix(&prefix))
            .collect();
        let base = slug.map_or_else(|| slugify(title), str::to_string);
        let slug = unique_slug(if base.is_empty() { "task" } else { &base }, &taken);
        let task =
            TaskSummary { id: TaskId(format!("{project}/{slug}")), project: project.into(), title: title.into() };
        if !meta.is_null() {
            self.meta.insert(task.id.clone(), meta);
        }
        self.tasks.push(task.clone());
        (task.clone(), Event::TaskAdded { task })
    }

    /// 付帯情報の 1 つのキーを書く（null なら消す）。中身は見ない（画面の PR の写しなど）。
    pub fn set_meta(&mut self, id: &TaskId, key: &str, value: Value) -> Result<(), UnknownTask> {
        self.find(id)?;
        let meta = self.meta.entry(id.clone()).or_insert_with(|| Value::Object(Default::default()));
        if !meta.is_object() {
            *meta = Value::Object(Default::default());
        }
        let map = meta.as_object_mut().expect("直前でオブジェクトにした");
        if value.is_null() {
            map.remove(key);
        } else {
            map.insert(key.into(), value);
        }
        if map.is_empty() {
            self.meta.remove(id);
        }
        Ok(())
    }

    /// 付帯情報の配列（`key`）を 1 件ずつ変え、変えた後の配列を返す。`remove` と中身まで等しい要素を消し、
    /// `put` を同じ `id` の要素と置き換える（無ければ末尾に足す）。配列でない値は空として扱う。
    /// 画面が配列を読んでから書くと、その間にほかのウィンドウが書いた分を消すので、ここで当てる。
    pub fn edit_meta_list(
        &mut self,
        id: &TaskId,
        key: &str,
        put: Option<Value>,
        remove: &[Value],
    ) -> Result<Vec<Value>, UnknownTask> {
        self.find(id)?;
        let mut list = match self.meta.get(id).and_then(|m| m.get(key)) {
            Some(Value::Array(a)) => a.clone(),
            _ => vec![],
        };
        list.retain(|v| !remove.contains(v));
        if let Some(p) = put {
            match list.iter_mut().find(|v| v.get("id") == p.get("id")) {
                Some(v) => *v = p,
                None => list.push(p),
            }
        }
        self.set_meta(id, key, if list.is_empty() { Value::Null } else { Value::Array(list.clone()) })?;
        Ok(list)
    }

    /// 対応済みにして一覧の末尾へ移す。対応済みの日時は持たないので、一覧の順が対応済みにした順になる（画面は逆順で新しい順に出す）。
    /// 未対応のタスクどうしの順は変わらない。
    pub fn mark_done(&mut self, id: &TaskId, cleanup: Cleanup) -> Result<Event, UnknownTask> {
        let at = self.find(id)?;
        let task = self.tasks.remove(at);
        self.tasks.push(task);
        self.done.insert(id.clone());
        Ok(Event::TaskMarkedDone { task: id.clone(), cleanup })
    }

    /// 一覧から消す（対応済み・付帯情報も）。ワークツリーとブランチは消さない。
    pub fn remove(&mut self, id: &TaskId) -> Result<Event, UnknownTask> {
        let at = self.find(id)?;
        self.tasks.remove(at);
        self.done.remove(id);
        self.meta.remove(id);
        self.retired.insert(id.clone());
        Ok(Event::TaskRemoved { task: id.clone() })
    }

    /// 使い回さない ID を足す（保存したものと、起動時に会話の記録が残っているもの）
    pub fn retire(&mut self, ids: impl IntoIterator<Item = TaskId>) {
        self.retired.extend(ids);
    }

    /// 使い回さない ID（保存する）
    pub fn retired(&self) -> &BTreeSet<TaskId> {
        &self.retired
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
    fn marking_done_moves_the_task_to_the_end_in_done_order() {
        let mut b = TaskBoard::default();
        b.seed(vec![t("web/a"), t("web/b"), t("web/c"), t("web/d")]);
        b.mark_done(&TaskId("web/b".into()), Cleanup::None).unwrap();
        b.mark_done(&TaskId("web/a".into()), Cleanup::None).unwrap();
        assert_eq!(ids(&b), ["web/c", "web/d", "web/b", "web/a"]);
        b.reopen(&TaskId("web/b".into())).unwrap();
        assert_eq!(ids(&b), ["web/c", "web/d", "web/b", "web/a"]);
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
        assert_eq!(b.add("web", "Fix login", None, Value::Null).0.id.0, "web/fix-login");
        assert_eq!(b.add("web", "Fix login", None, Value::Null).0.id.0, "web/fix-login-2");
        assert_eq!(b.add("cli", "Fix login", None, Value::Null).0.id.0, "cli/fix-login");
        assert_eq!(b.add("web", "日本語だけ", None, Value::Null).0.id.0, "web/task");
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
