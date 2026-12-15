use std::path::Path;

use asterism_kernel::{event::TaskSummary, id::TaskId};
use asterism_task::{
    board::TaskView,
    repository::{RepositoryError, TaskRepository},
};
use rusqlite::{Connection, params};
use serde_json::Value;

use crate::schema::migrate;

/// タスクの並びと対応済みを SQLite に保存する。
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
        let conn = Connection::open(path).map_err(|e| err(format!("{} を開けない: {e}", path.display())))?;
        migrate(&conn).map_err(|e| err(format!("{}: {e}", path.display())))?;
        Ok(Self { conn })
    }
}

impl TaskRepository for SqliteTaskRepository {
    fn load(&self) -> Result<Vec<TaskView>, RepositoryError> {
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

    /// 一覧を丸ごと書き直す（1 つのトランザクションで。途中で失敗したら前の内容のまま）。
    fn save(&self, tasks: &[TaskView]) -> Result<(), RepositoryError> {
        let tx = self.conn.unchecked_transaction().map_err(err)?;
        tx.execute("DELETE FROM tasks", []).map_err(err)?;
        {
            let mut insert = tx
                .prepare("INSERT INTO tasks (id, project, title, position, done, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
                .map_err(err)?;
            for (i, v) in tasks.iter().enumerate() {
                let meta = (!v.meta.is_null()).then(|| v.meta.to_string());
                insert
                    .execute(params![v.task.id.as_str(), v.task.project, v.task.title, i as i64, v.done as i64, meta])
                    .map_err(err)?;
            }
        }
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

    #[test]
    fn meta_round_trips_as_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let repo = SqliteTaskRepository::open(&path).unwrap();
        let with_meta =
            TaskView { meta: serde_json::json!({"agent": "codex", "issues": [{"number": 1}]}), ..view("p/a", false) };
        repo.save(&[with_meta.clone(), view("p/b", true)]).unwrap();
        assert_eq!(SqliteTaskRepository::open(&path).unwrap().load().unwrap(), vec![with_meta, view("p/b", true)]);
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
        assert_eq!(repo.load().unwrap(), vec![view("p/b", false), view("p/a", true)]);
        let v: i64 = repo.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, 2);
    }

    #[test]
    fn saved_order_and_done_survive_reopening() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let repo = SqliteTaskRepository::open(&path).unwrap();
        assert_eq!(repo.load().unwrap(), vec![]);
        repo.save(&[view("p/b", false), view("p/a", true)]).unwrap();
        repo.save(&[view("p/c", false), view("p/b", false), view("p/a", true)]).unwrap();
        drop(repo);
        let again = SqliteTaskRepository::open(&path).unwrap();
        assert_eq!(again.load().unwrap(), vec![view("p/c", false), view("p/b", false), view("p/a", true)]);
    }

    #[test]
    fn a_db_from_a_newer_version_is_refused_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        Connection::open(&path).unwrap().execute_batch("PRAGMA user_version = 99;").unwrap();
        let e = SqliteTaskRepository::open(&path).err().expect("新しすぎる版は開かない");
        assert!(e.0.contains("新しい Asterism"), "{e}");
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
