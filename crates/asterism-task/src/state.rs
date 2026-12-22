use crate::{
    board::{TaskBoard, TaskView},
    layout_commands::Layouts,
    project::{ProjectList, ProjectRow},
};

/// asterism-task が持つ状態の全部（タスク・プロジェクト・作業場所ごとのタブの配置）。保存と、変わったかどうかの比較はこの単位で行う。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct State {
    pub tasks: TaskBoard,
    pub projects: ProjectList,
    pub layouts: Layouts,
}

/// 保存する形（port の受け渡し）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StateRows {
    /// 順番が並び順
    pub tasks: Vec<TaskView>,
    /// 一覧から外したものも含む
    pub projects: Vec<ProjectRow>,
    /// 作業場所の ID → タブの配置（画面の JSON）
    pub layouts: Layouts,
}

impl State {
    pub fn from_rows(rows: StateRows) -> Self {
        Self {
            tasks: TaskBoard::from_list(rows.tasks),
            projects: ProjectList::from_rows(rows.projects),
            layouts: rows.layouts,
        }
    }

    pub fn rows(&self) -> StateRows {
        StateRows { tasks: self.tasks.list(), projects: self.projects.rows().to_vec(), layouts: self.layouts.clone() }
    }
}
