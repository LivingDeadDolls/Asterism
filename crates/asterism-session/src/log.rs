use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// 会話の記録の 1 行。`kind` は書く側が決める種類（`emit`・`user`・`resolve` など）、`entry` は中身（core は見ない）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LogEntry {
    /// セッションの中での通し番号（1 から）
    pub seq: u64,
    pub kind: String,
    pub entry: Value,
}

/// 会話の記録の保存先（port）。追記だけで、書き換えも消去もしない（DESIGN §2「永続化」）。
/// 実装は adapter の crate（asterism-adapter-sqlite）と、この crate のメモリ版。
pub trait SessionLog: Send {
    /// 末尾にまとめて足し（まとめて 1 回で書く）、最後の行の通し番号を返す。`rows` は（種類、中身）。
    fn append(&mut self, session: &str, rows: &[(String, Value)]) -> Result<u64, LogError>;
    /// 新しいほうから `limit` 行（古い順に並べて返す）。`kind` を渡すとその種類だけ。
    fn read(&self, session: &str, kind: Option<&str>, limit: usize) -> Result<Vec<LogEntry>, LogError>;
    /// 記録のあるセッションと、その行数。
    fn sessions(&self) -> Result<Vec<(String, u64)>, LogError>;
}

/// 保存先の誤り（人が読める文）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogError(pub String);

impl std::fmt::Display for LogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// メモリだけの記録（保存しない core と、テストで使う）。
#[derive(Debug, Default)]
pub struct MemorySessionLog {
    rows: BTreeMap<String, Vec<LogEntry>>,
}

impl SessionLog for MemorySessionLog {
    fn append(&mut self, session: &str, rows: &[(String, Value)]) -> Result<u64, LogError> {
        let log = self.rows.entry(session.to_string()).or_default();
        for (kind, entry) in rows {
            let seq = log.len() as u64 + 1;
            log.push(LogEntry { seq, kind: kind.clone(), entry: entry.clone() });
        }
        Ok(log.len() as u64)
    }

    fn read(&self, session: &str, kind: Option<&str>, limit: usize) -> Result<Vec<LogEntry>, LogError> {
        let rows: Vec<&LogEntry> =
            self.rows.get(session).into_iter().flatten().filter(|r| kind.is_none_or(|k| r.kind == k)).collect();
        Ok(rows[rows.len().saturating_sub(limit)..].iter().map(|r| (*r).clone()).collect())
    }

    fn sessions(&self) -> Result<Vec<(String, u64)>, LogError> {
        Ok(self.rows.iter().map(|(k, v)| (k.clone(), v.len() as u64)).collect())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn memory_log_appends_and_reads_the_latest_rows_in_order() {
        let mut log = MemorySessionLog::default();
        for i in 0..5 {
            log.append("web-app/a", &[(if i == 2 { "resolve" } else { "emit" }.to_string(), json!(i))]).unwrap();
        }
        let last2: Vec<u64> = log.read("web-app/a", None, 2).unwrap().iter().map(|r| r.seq).collect();
        assert_eq!(last2, [4, 5]);
        assert_eq!(log.read("web-app/a", Some("resolve"), 10).unwrap()[0].entry, json!(2));
        assert_eq!(log.sessions().unwrap(), [("web-app/a".to_string(), 5)]);
        assert!(log.read("nope", None, 10).unwrap().is_empty());
    }
}
