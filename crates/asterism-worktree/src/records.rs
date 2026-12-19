//! タスクとワークツリーの対応（どのリポジトリの、どのフォルダとブランチか）。状態（変更の有無など）は持たず、git から読む。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// タスク 1 つのワークツリー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeRecord {
    pub repo_root: String,
    pub path: String,
    pub branch: String,
}

/// タスクの ID → ワークツリー。
pub type Records = BTreeMap<String, WorktreeRecord>;

/// 記録の保存先の port（実装は asterism-adapter-sqlite）。
pub trait RecordStore: Send {
    fn load(&self) -> Result<Records, String>;
    /// 1 件を書く（None なら消す）
    fn put(&self, task: &str, record: Option<&WorktreeRecord>) -> Result<(), String>;
}

/// 保存しない記録（テスト・ブラウザ用の書き出しなど）。
#[derive(Default)]
pub struct MemoryRecordStore;

impl RecordStore for MemoryRecordStore {
    fn load(&self) -> Result<Records, String> {
        Ok(Records::new())
    }
    fn put(&self, _: &str, _: Option<&WorktreeRecord>) -> Result<(), String> {
        Ok(())
    }
}
