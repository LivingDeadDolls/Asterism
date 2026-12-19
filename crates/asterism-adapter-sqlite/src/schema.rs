use rusqlite::Connection;

/// 表の形の版（`PRAGMA user_version`）。表を変えたら上げ、`migrate` に古い版からの手順を足す。
/// 1: tasks（id, project, title, position, done） / 2: tasks に meta（画面の付帯情報の JSON） / 3: projects（name, root, position, removed）
/// / 4: layouts（key, layout。作業場所ごとのタブの配置の JSON） / 5: session_log（会話の記録。追記だけ）
/// / 6: worktrees（task, repo_root, path, branch。タスクとワークツリーの対応） / 7: worktrees に base（分岐元）
///
/// 表を足すだけの変更は版を上げず、`ADDED_TABLES` に足す（前の版のアプリは知らない版の DB を開けないが、
/// 知らない表は無視するので、同じ ~/.asterism を前の版と行き来できる）。
pub(crate) const VERSION: i64 = 7;

/// 版を上げずに足した表。毎回「無ければ作る」。
/// retired_tasks（id。消したタスクの ID。新しいタスクに使い回さない）
const ADDED_TABLES: &str = "CREATE TABLE IF NOT EXISTS retired_tasks (id TEXT PRIMARY KEY);";

/// 表を今の版にする。知らない（新しすぎる）版の DB には触らず、誤りを返す（消したり作り直したりしない）。
/// 各段の手順は 1 つのトランザクションで、版の書き換えも含めて当てる。
pub(crate) fn migrate(conn: &Connection) -> Result<(), String> {
    let found: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    if found > VERSION {
        return Err(format!(
            "このデータベースは新しいバージョンの Asterism で作成されています（スキーマ {found}。このバージョンは {VERSION} まで対応）"
        ));
    }
    let steps: [(i64, &str); 7] = [
        (
            1,
            "CREATE TABLE IF NOT EXISTS tasks (
               id       TEXT PRIMARY KEY,
               project  TEXT NOT NULL,
               title    TEXT NOT NULL,
               position INTEGER NOT NULL,
               done     INTEGER NOT NULL
             );",
        ),
        (2, "ALTER TABLE tasks ADD COLUMN meta TEXT;"),
        (
            3,
            "CREATE TABLE IF NOT EXISTS projects (
               name     TEXT PRIMARY KEY,
               root     TEXT NOT NULL,
               position INTEGER NOT NULL,
               removed  INTEGER NOT NULL
             );",
        ),
        (4, "CREATE TABLE IF NOT EXISTS layouts (key TEXT PRIMARY KEY, layout TEXT NOT NULL);"),
        (
            5,
            "CREATE TABLE IF NOT EXISTS session_log (
               session TEXT NOT NULL,
               seq     INTEGER NOT NULL,
               kind    TEXT NOT NULL,
               entry   TEXT NOT NULL,
               at      INTEGER NOT NULL DEFAULT (unixepoch()),
               PRIMARY KEY (session, seq)
             );",
        ),
        (
            6,
            "CREATE TABLE IF NOT EXISTS worktrees (
               task      TEXT PRIMARY KEY,
               repo_root TEXT NOT NULL,
               path      TEXT NOT NULL,
               branch    TEXT NOT NULL
             );",
        ),
        (7, "ALTER TABLE worktrees ADD COLUMN base TEXT;"),
    ];
    for (to, sql) in steps.iter().filter(|(to, _)| *to > found) {
        conn.execute_batch(&format!("BEGIN; {sql} PRAGMA user_version = {to}; COMMIT;")).map_err(|e| e.to_string())?;
    }
    conn.execute_batch(ADDED_TABLES).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn added_tables_keep_the_version_so_the_previous_app_still_opens_the_db() {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        migrate(&conn).unwrap();
        let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, 7, "前の版（7 まで対応）が開けるように、表を足しても版は上げない");
        let n: i64 = conn.query_row("SELECT count(*) FROM retired_tasks", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }
}
