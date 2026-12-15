use rusqlite::Connection;

/// 表の形の版（`PRAGMA user_version`）。表を変えたら上げ、`migrate` に古い版からの手順を足す。
pub(crate) const VERSION: i64 = 1;

/// 表を今の版にする。知らない（新しすぎる）版の DB には触らず、誤りを返す（消したり作り直したりしない）。
pub(crate) fn migrate(conn: &Connection) -> Result<(), String> {
    let found: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    if found > VERSION {
        return Err(format!("この DB は新しい Asterism で作られています（版 {found}、この版は {VERSION} まで）"));
    }
    if found < 1 {
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE IF NOT EXISTS tasks (
               id       TEXT PRIMARY KEY,
               project  TEXT NOT NULL,
               title    TEXT NOT NULL,
               position INTEGER NOT NULL,
               done     INTEGER NOT NULL
             );
             PRAGMA user_version = 1;
             COMMIT;",
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
