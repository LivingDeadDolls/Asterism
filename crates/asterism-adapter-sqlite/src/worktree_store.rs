use std::path::Path;

use asterism_worktree::records::{RecordStore, Records, WorktreeRecord};
use rusqlite::{Connection, params};

use crate::schema::migrate;

/// タスクとワークツリーの対応を SQLite に保存する（`worktrees` 表）。タスクの状態と同じ DB ファイルを、別の接続で開く。
pub struct SqliteWorktreeStore {
    conn: Connection,
}

impl SqliteWorktreeStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let conn = Connection::open(path).map_err(|e| format!("{} を開けません: {e}", path.display()))?;
        migrate(&conn).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self { conn })
    }
}

impl RecordStore for SqliteWorktreeStore {
    fn load(&self) -> Result<Records, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT task, repo_root, path, branch, base FROM worktrees")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    WorktreeRecord { repo_root: r.get(1)?, path: r.get(2)?, branch: r.get(3)?, base: r.get(4)? },
                ))
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Records, _>>().map_err(|e| e.to_string())
    }

    fn put(&self, task: &str, record: Option<&WorktreeRecord>) -> Result<(), String> {
        let result = match record {
            Some(r) => self.conn.execute(
                "INSERT INTO worktrees (task, repo_root, path, branch, base) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(task) DO UPDATE SET repo_root = excluded.repo_root, path = excluded.path,
                   branch = excluded.branch, base = excluded.base",
                params![task, r.repo_root, r.path, r.branch, r.base],
            ),
            None => self.conn.execute("DELETE FROM worktrees WHERE task = ?1", params![task]),
        };
        result.map(drop).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_survive_reopening_and_can_be_replaced_or_removed() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("state.db");
        let rec = |b: &str| WorktreeRecord {
            repo_root: "/r".into(),
            path: "/w/a".into(),
            branch: b.into(),
            base: Some(format!("base-of-{b}")),
        };
        {
            let s = SqliteWorktreeStore::open(&db).unwrap();
            s.put("web/a", Some(&rec("asterism/a"))).unwrap();
            s.put("web/a", Some(&rec("asterism/a2"))).unwrap();
            s.put("web/b", Some(&rec("asterism/b"))).unwrap();
            s.put("web/b", None).unwrap();
        }
        let s = SqliteWorktreeStore::open(&db).unwrap();
        let all = s.load().unwrap();
        assert_eq!(all.keys().collect::<Vec<_>>(), ["web/a"]);
        assert_eq!(all["web/a"].branch, "asterism/a2");
        assert_eq!(all["web/a"].base.as_deref(), Some("base-of-asterism/a2"));
    }

    #[test]
    fn records_from_version_6_keep_working_without_a_base() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("state.db");
        {
            let c = Connection::open(&db).unwrap();
            c.execute_batch(
                "CREATE TABLE worktrees (task TEXT PRIMARY KEY, repo_root TEXT NOT NULL, path TEXT NOT NULL, branch TEXT NOT NULL);
                 INSERT INTO worktrees VALUES ('web/old', '/r', '/w/old', 'asterism/old');
                 PRAGMA user_version = 6;",
            )
            .unwrap();
        }
        let s = SqliteWorktreeStore::open(&db).unwrap();
        let old = &s.load().unwrap()["web/old"];
        assert_eq!((old.branch.as_str(), old.base.as_deref()), ("asterism/old", None));
    }
}
