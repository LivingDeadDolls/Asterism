use serde::{Deserialize, Serialize};

use crate::id::TaskId;

/// 責務をまたいで知らせる出来事（DESIGN §3.2 の 2）。受け手は asterism-core の対応表にまとめる。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    /// タスクが一覧に加わった
    TaskAdded { task: TaskSummary },
    /// タスクを対応済みにした。`cleanup` は利用者が選んだ片付け
    TaskMarkedDone { task: TaskId, cleanup: Cleanup },
    /// 対応済みを取り消した
    TaskReopened { task: TaskId },
    /// タスクの並び順が変わった（全体の新しい順）
    TaskOrderChanged { order: Vec<TaskId> },
}

/// イベントの種類（対応表の見出しに使う）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventKind {
    TaskAdded,
    TaskMarkedDone,
    TaskReopened,
    TaskOrderChanged,
}

impl EventKind {
    pub const ALL: [EventKind; 4] =
        [EventKind::TaskAdded, EventKind::TaskMarkedDone, EventKind::TaskReopened, EventKind::TaskOrderChanged];
}

impl Event {
    pub fn kind(&self) -> EventKind {
        match self {
            Event::TaskAdded { .. } => EventKind::TaskAdded,
            Event::TaskMarkedDone { .. } => EventKind::TaskMarkedDone,
            Event::TaskReopened { .. } => EventKind::TaskReopened,
            Event::TaskOrderChanged { .. } => EventKind::TaskOrderChanged,
        }
    }
}

/// イベントに載せるタスクの最小限の情報。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TaskSummary {
    pub id: TaskId,
    pub project: String,
    pub title: String,
}

/// 対応済みにするときの片付け（DESIGN §2「対応済みにする」の 3 択）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Cleanup {
    /// 片付けない
    #[default]
    None,
    /// ワークツリーだけ削除
    Worktree,
    /// ワークツリーとローカルブランチを削除
    WorktreeAndBranch,
}
