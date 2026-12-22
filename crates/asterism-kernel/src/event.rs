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
    /// タスクを一覧から消した（ワークツリーとブランチは消さない）
    TaskRemoved { task: TaskId },
    /// タスクの並び順が変わった（全体の新しい順）
    TaskOrderChanged { order: Vec<TaskId> },
    /// タスクの付帯情報（画面が持つ meta。起動の条件・PR など）が変わった。受け手は一覧を取り直す
    TaskMetaChanged { task: TaskId },
    /// プロジェクトの一覧が変わった（足した・外した・戻した）。受け手は一覧を取り直す
    ProjectsChanged,
    /// タスクに関連付けたワークツリーが変わった（`worktree.attach` で関連付けた・ほかのタスクに移って外れた）。受け手は場所を読み直す
    WorktreeChanged { task: TaskId },
}

/// イベントの種類（対応表の見出しに使う）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventKind {
    TaskAdded,
    TaskMarkedDone,
    TaskReopened,
    TaskRemoved,
    TaskOrderChanged,
    TaskMetaChanged,
    ProjectsChanged,
    WorktreeChanged,
}

impl EventKind {
    pub const ALL: [EventKind; 8] = [
        EventKind::TaskAdded,
        EventKind::TaskMarkedDone,
        EventKind::TaskReopened,
        EventKind::TaskRemoved,
        EventKind::TaskOrderChanged,
        EventKind::TaskMetaChanged,
        EventKind::ProjectsChanged,
        EventKind::WorktreeChanged,
    ];
}

impl Event {
    pub fn kind(&self) -> EventKind {
        match self {
            Event::TaskAdded { .. } => EventKind::TaskAdded,
            Event::TaskMarkedDone { .. } => EventKind::TaskMarkedDone,
            Event::TaskReopened { .. } => EventKind::TaskReopened,
            Event::TaskRemoved { .. } => EventKind::TaskRemoved,
            Event::TaskOrderChanged { .. } => EventKind::TaskOrderChanged,
            Event::TaskMetaChanged { .. } => EventKind::TaskMetaChanged,
            Event::ProjectsChanged => EventKind::ProjectsChanged,
            Event::WorktreeChanged { .. } => EventKind::WorktreeChanged,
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

/// 対応済みにするときのクリーンアップ（DESIGN §2「対応済みにする」の 3 択）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Cleanup {
    /// クリーンアップしない
    #[default]
    None,
    /// ワークツリーだけ削除
    Worktree,
    /// ワークツリーとローカルブランチを削除
    WorktreeAndBranch,
}
