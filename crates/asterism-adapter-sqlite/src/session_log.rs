use std::path::Path;

use asterism_session::log::{LogEntry, LogError, SessionLog};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::Value;

use crate::schema::migrate;

/// 会話の記録を SQLite に追記する（`session_log` 表。書き換えも消去もしない）。
/// タスクの状態と同じ DB ファイルを、別の接続で開く。
pub struct SqliteSessionLog {
    conn: Connection,
}

fn err(e: impl std::fmt::Display) -> LogError {
    LogError(e.to_string())
}

impl SqliteSessionLog {
    pub fn open(path: &Path) -> Result<Self, LogError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(err)?;
        }
        let conn = Connection::open(path).map_err(|e| err(format!("{} を開けません: {e}", path.display())))?;
        migrate(&conn).map_err(|e| err(format!("{}: {e}", path.display())))?;
        Ok(Self { conn })
    }
}

impl SessionLog for SqliteSessionLog {
    fn append(&mut self, session: &str, rows: &[(String, Value)]) -> Result<u64, LogError> {
        // 初めから書き込みのロックを取る（読んでから書く DEFERRED だと、別の接続のタスクの保存と重なったとき、
        // 待たずに database is locked で失敗し、その行が記録から消える）
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let last: Option<i64> = tx
            .query_row("SELECT MAX(seq) FROM session_log WHERE session = ?1", params![session], |r| r.get(0))
            .optional()
            .map_err(err)?
            .flatten();
        let mut seq = last.unwrap_or(0);
        {
            let mut insert = tx
                .prepare("INSERT INTO session_log (session, seq, kind, entry) VALUES (?1, ?2, ?3, ?4)")
                .map_err(err)?;
            for (kind, entry) in rows {
                seq += 1;
                insert.execute(params![session, seq, kind, entry.to_string()]).map_err(err)?;
            }
        }
        tx.commit().map_err(err)?;
        Ok(seq as u64)
    }

    fn read(&self, session: &str, kind: Option<&str>, limit: usize) -> Result<Vec<LogEntry>, LogError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT seq, kind, entry FROM session_log WHERE session = ?1 AND (?2 IS NULL OR kind = ?2)
                 ORDER BY seq DESC LIMIT ?3",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map(params![session, kind, limit as i64], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
            })
            .map_err(err)?;
        let mut out = vec![];
        for row in rows {
            let (seq, kind, entry) = row.map_err(err)?;
            // 読めない行は中身を null にして残す（通し番号と種類は失わない）
            out.push(LogEntry { seq: seq as u64, kind, entry: serde_json::from_str(&entry).unwrap_or(Value::Null) });
        }
        out.reverse();
        Ok(out)
    }

    fn sessions(&self) -> Result<Vec<(String, u64)>, LogError> {
        let mut stmt = self
            .conn
            .prepare("SELECT session, COUNT(*) FROM session_log GROUP BY session ORDER BY session")
            .map_err(err)?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn appended_rows_survive_reopening_and_read_the_latest_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let mut log = SqliteSessionLog::open(&path).unwrap();
        for i in 1..=4 {
            assert_eq!(
                log.append("web-app/a", &[(if i == 3 { "resolve" } else { "emit" }.to_string(), json!({"n": i}))])
                    .unwrap(),
                i
            );
        }
        log.append("side:web-app/a", &[("user".to_string(), json!({"text": "やあ"}))]).unwrap();
        drop(log);
        let log = SqliteSessionLog::open(&path).unwrap();
        let latest: Vec<u64> = log.read("web-app/a", None, 2).unwrap().iter().map(|r| r.seq).collect();
        assert_eq!(latest, [3, 4]);
        assert_eq!(log.read("web-app/a", Some("resolve"), 10).unwrap()[0].entry, json!({"n": 3}));
        assert_eq!(log.sessions().unwrap(), [("side:web-app/a".to_string(), 1), ("web-app/a".to_string(), 4)]);
    }
}
