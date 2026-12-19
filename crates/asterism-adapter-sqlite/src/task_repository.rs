use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use asterism_kernel::{event::TaskSummary, id::TaskId};
use asterism_task::{
    board::TaskView,
    project::{Project, ProjectRow},
    repository::{RepositoryError, TaskRepository},
    state::StateRows,
};
use rusqlite::{Connection, Transaction, params};
use serde_json::Value;

use crate::schema::migrate;

/// タスク（並び・対応済み・付帯情報）とプロジェクトを SQLite に保存する。
// shortcut: 同じ DB を 2 つのアプリが開くと、後に書いたほうが勝つ。二重起動を防ぐのはソケット（asterism-protocol）だけ
pub struct SqliteTaskRepository {
    conn: Connection,
}

fn err(e: impl std::fmt::Display) -> RepositoryError {
    RepositoryError(e.to_string())
}

impl SqliteTaskRepository {
    /// DB を開き（なければ作り）、表を今の版にする。
    pub fn open(path: &Path) -> Result<Self, RepositoryError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(err)?;
        }
        let conn = Connection::open(path).map_err(|e| err(format!("{} を開けません: {e}", path.display())))?;
        migrate(&conn).map_err(|e| err(format!("{}: {e}", path.display())))?;
        Ok(Self { conn })
    }

    fn load_tasks(&self) -> Result<Vec<TaskView>, RepositoryError> {
        let mut stmt =
            self.conn.prepare("SELECT id, project, title, done, meta FROM tasks ORDER BY position").map_err(err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    TaskSummary { id: TaskId(r.get(0)?), project: r.get(1)?, title: r.get(2)? },
                    r.get::<_, i64>(3)? != 0,
                    r.get::<_, Option<String>>(4)?,
                ))
            })
            .map_err(err)?;
        rows.map(|row| {
            let (task, done, meta) = row.map_err(err)?;
            // 読めない付帯情報は、そのタスクだけ付帯情報なしで続ける（並びと対応済みは失わない）
            let meta = meta.and_then(|m| serde_json::from_str(&m).ok()).unwrap_or(Value::Null);
            Ok(TaskView { task, done, meta })
        })
        .collect()
    }

    /// 読めない配置は捨てる（画面は初期配置に戻すだけで、ほかは失わない）
    fn load_layouts(&self) -> Result<BTreeMap<String, Value>, RepositoryError> {
        let mut stmt = self.conn.prepare("SELECT key, layout FROM layouts").map_err(err)?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(err)?;
        let mut out = BTreeMap::new();
        for row in rows {
            let (key, layout) = row.map_err(err)?;
            if let Ok(v) = serde_json::from_str(&layout) {
                out.insert(key, v);
            }
        }
        Ok(out)
    }

    fn load_projects(&self) -> Result<Vec<ProjectRow>, RepositoryError> {
        let mut stmt = self.conn.prepare("SELECT name, root, removed FROM projects ORDER BY position").map_err(err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(ProjectRow {
                    project: Project { name: r.get(0)?, root: r.get(1)? },
                    removed: r.get::<_, i64>(2)? != 0,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    fn load_retired(&self) -> Result<BTreeSet<TaskId>, RepositoryError> {
        let mut stmt = self.conn.prepare("SELECT id FROM retired_tasks").map_err(err)?;
        let rows = stmt.query_map([], |r| Ok(TaskId(r.get(0)?))).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }
}

fn save_tasks(tx: &Transaction, tasks: &[TaskView]) -> Result<(), RepositoryError> {
    tx.execute("DELETE FROM tasks", []).map_err(err)?;
    let mut insert = tx
        .prepare("INSERT INTO tasks (id, project, title, position, done, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
        .map_err(err)?;
    for (i, v) in tasks.iter().enumerate() {
        let meta = (!v.meta.is_null()).then(|| v.meta.to_string());
        insert
            .execute(params![v.task.id.as_str(), v.task.project, v.task.title, i as i64, v.done as i64, meta])
            .map_err(err)?;
    }
    Ok(())
}

fn save_projects(tx: &Transaction, projects: &[ProjectRow]) -> Result<(), RepositoryError> {
    tx.execute("DELETE FROM projects", []).map_err(err)?;
    let mut insert =
        tx.prepare("INSERT INTO projects (name, root, position, removed) VALUES (?1, ?2, ?3, ?4)").map_err(err)?;
    for (i, p) in projects.iter().enumerate() {
        insert.execute(params![p.project.name, p.project.root, i as i64, p.removed as i64]).map_err(err)?;
    }
    Ok(())
}

fn save_layouts(tx: &Transaction, layouts: &BTreeMap<String, Value>) -> Result<(), RepositoryError> {
    tx.execute("DELETE FROM layouts", []).map_err(err)?;
    let mut insert = tx.prepare("INSERT INTO layouts (key, layout) VALUES (?1, ?2)").map_err(err)?;
    for (key, layout) in layouts {
        insert.execute(params![key, layout.to_string()]).map_err(err)?;
    }
    Ok(())
}

fn save_retired(tx: &Transaction, retired: &BTreeSet<TaskId>) -> Result<(), RepositoryError> {
    tx.execute("DELETE FROM retired_tasks", []).map_err(err)?;
    let mut insert = tx.prepare("INSERT INTO retired_tasks (id) VALUES (?1)").map_err(err)?;
    for id in retired {
        insert.execute(params![id.as_str()]).map_err(err)?;
    }
    Ok(())
}

impl TaskRepository for SqliteTaskRepository {
    fn load(&self) -> Result<StateRows, RepositoryError> {
        Ok(StateRows {
            tasks: self.load_tasks()?,
            projects: self.load_projects()?,
            layouts: self.load_layouts()?,
            retired: self.load_retired()?,
        })
    }

    /// タスクとプロジェクトを丸ごと書き直す（1 つのトランザクションで。途中で失敗したら前の内容のまま）。
    fn save(&self, state: &StateRows) -> Result<(), RepositoryError> {
        let tx = self.conn.unchecked_transaction().map_err(err)?;
        save_tasks(&tx, &state.tasks)?;
        save_projects(&tx, &state.projects)?;
        save_layouts(&tx, &state.layouts)?;
        save_retired(&tx, &state.retired)?;
        tx.commit().map_err(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(id: &str, done: bool) -> TaskView {
        TaskView {
            task: TaskSummary { id: TaskId(id.into()), project: "p".into(), title: format!("{id} の名前") },
            done,
            meta: Value::Null,
        }
    }

    fn tasks(list: Vec<TaskView>) -> StateRows {
        StateRows { tasks: list, ..Default::default() }
    }

    fn project(name: &str, removed: bool) -> ProjectRow {
        ProjectRow { project: Project { name: name.into(), root: format!("/w/{name}") }, removed }
    }

    #[test]
    fn tasks_and_projects_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let repo = SqliteTaskRepository::open(&path).unwrap();
        let with_meta =
            TaskView { meta: serde_json::json!({"agent": "codex", "issues": [{"number": 1}]}), ..view("p/a", false) };
        let state = StateRows {
            tasks: vec![with_meta, view("p/b", true)],
            projects: vec![project("web-app", false), project("cli-tool", true)],
            layouts: BTreeMap::from([("web-app/a".to_string(), serde_json::json!({"grid": {"root": 1}}))]),
            retired: BTreeSet::from([TaskId("p/gone".into())]),
        };
        repo.save(&state).unwrap();
        assert_eq!(SqliteTaskRepository::open(&path).unwrap().load().unwrap(), state);
    }

    #[test]
    fn a_version_1_db_is_migrated_and_keeps_its_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TABLE tasks (id TEXT PRIMARY KEY, project TEXT NOT NULL, title TEXT NOT NULL,
                   position INTEGER NOT NULL, done INTEGER NOT NULL);
                 INSERT INTO tasks VALUES ('p/b', 'p', 'p/b の名前', 0, 0), ('p/a', 'p', 'p/a の名前', 1, 1);
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        let repo = SqliteTaskRepository::open(&path).unwrap();
        assert_eq!(repo.load().unwrap(), tasks(vec![view("p/b", false), view("p/a", true)]));
        let v: i64 = repo.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, crate::schema::VERSION);
    }

    #[test]
    fn a_version_2_db_is_migrated_and_keeps_its_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TABLE tasks (id TEXT PRIMARY KEY, project TEXT NOT NULL, title TEXT NOT NULL,
                   position INTEGER NOT NULL, done INTEGER NOT NULL, meta TEXT);
                 INSERT INTO tasks VALUES ('p/a', 'p', 'p/a の名前', 0, 1, '{\"agent\":\"codex\"}');
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        let repo = SqliteTaskRepository::open(&path).unwrap();
        let loaded = repo.load().unwrap();
        assert_eq!(loaded.tasks, vec![TaskView { meta: serde_json::json!({"agent": "codex"}), ..view("p/a", true) }]);
        assert_eq!(loaded.projects, vec![], "版 2 にはプロジェクトがない（画面が seed する）");
        let v: i64 = repo.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, crate::schema::VERSION);
    }

    #[test]
    fn saved_order_and_done_survive_reopening() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let repo = SqliteTaskRepository::open(&path).unwrap();
        assert_eq!(repo.load().unwrap(), StateRows::default());
        repo.save(&tasks(vec![view("p/b", false), view("p/a", true)])).unwrap();
        repo.save(&tasks(vec![view("p/c", false), view("p/b", false), view("p/a", true)])).unwrap();
        drop(repo);
        let again = SqliteTaskRepository::open(&path).unwrap();
        assert_eq!(again.load().unwrap(), tasks(vec![view("p/c", false), view("p/b", false), view("p/a", true)]));
    }

    #[test]
    fn a_db_from_a_newer_version_is_refused_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        Connection::open(&path).unwrap().execute_batch("PRAGMA user_version = 99;").unwrap();
        let e = SqliteTaskRepository::open(&path).err().expect("新しすぎる版は開かない");
        assert!(e.0.contains("新しいバージョンの Asterism"), "{e}");
        assert!(path.exists(), "消さない");
        let v: i64 = Connection::open(&path).unwrap().query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, 99, "触らない");
    }

    #[test]
    fn a_file_that_is_not_sqlite_is_an_error_not_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        std::fs::write(&path, "これは DB ではない").unwrap();
        assert!(SqliteTaskRepository::open(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "これは DB ではない");
    }
}
