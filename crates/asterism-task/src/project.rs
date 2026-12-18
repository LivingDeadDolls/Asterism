use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::slug::unique_slug;

/// プロジェクト（リポジトリのフォルダ）。名前はタスクの ID の前半になるので、一度決めたら変えない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Project {
    pub name: String,
    pub root: String,
}

/// 保存する行（一覧から外したものも、印を付けて残す。seed で戻ってこないように）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRow {
    pub project: Project,
    pub removed: bool,
}

/// プロジェクトの一覧（並びは足した順）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ProjectList {
    rows: Vec<ProjectRow>,
}

impl ProjectList {
    pub fn from_rows(rows: Vec<ProjectRow>) -> Self {
        Self { rows }
    }

    pub fn rows(&self) -> &[ProjectRow] {
        &self.rows
    }

    /// 一覧に出すもの（外したものは出さない）。
    pub fn list(&self) -> Vec<Project> {
        self.rows.iter().filter(|r| !r.removed).map(|r| r.project.clone()).collect()
    }

    /// フォルダを足す。同じフォルダがあれば（外したものでも）一覧に戻してそれを返す。
    /// 名前はフォルダ名で、重なれば -2, -3 … を付ける。
    pub fn add(&mut self, root: &str) -> Project {
        // 前に末尾の / つきで足した行とも同じフォルダとみなす
        let same = |r: &ProjectRow| r.project.root.trim_end_matches('/') == root.trim_end_matches('/');
        if let Some(r) = self.rows.iter_mut().find(|r| same(r)) {
            r.removed = false;
            return r.project.clone();
        }
        let base = Path::new(root.trim_end_matches('/'))
            .file_name()
            .map_or_else(|| root.to_string(), |n| n.to_string_lossy().into_owned());
        let taken: Vec<&str> = self.rows.iter().map(|r| r.project.name.as_str()).collect();
        let project = Project { name: unique_slug(&base, &taken), root: root.to_string() };
        self.rows.push(ProjectRow { project: project.clone(), removed: false });
        project
    }

    /// 一覧から外す（フォルダには触らない）。あったら true。
    pub fn remove(&mut self, name: &str) -> bool {
        match self.rows.iter_mut().find(|r| r.project.name == name && !r.removed) {
            Some(r) => {
                r.removed = true;
                true
            }
            None => false,
        }
    }

    /// 知らない名前のものだけを足す（外したものは戻さない。起動のたびに画面が呼んでも変わらない）。
    pub fn seed(&mut self, projects: Vec<Project>) {
        for p in projects {
            if !self.rows.iter().any(|r| r.project.name == p.name) {
                self.rows.push(ProjectRow { project: p, removed: false });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(name: &str, root: &str) -> Project {
        Project { name: name.into(), root: root.into() }
    }

    #[test]
    fn add_names_by_folder_and_resolves_clashes() {
        let mut l = ProjectList::default();
        assert_eq!(l.add("/w/web-app"), p("web-app", "/w/web-app"));
        assert_eq!(l.add("/other/web-app/"), p("web-app-2", "/other/web-app/"));
        assert_eq!(l.add("/w/web-app"), p("web-app", "/w/web-app"), "同じフォルダは同じもの");
        assert_eq!(l.add("/other/web-app"), p("web-app-2", "/other/web-app/"), "末尾の / の有無は同じフォルダ");
        assert_eq!(l.list().len(), 2);
    }

    #[test]
    fn removed_projects_stay_out_of_seeds_but_come_back_when_added_again() {
        let mut l = ProjectList::default();
        l.seed(vec![p("web-app", "/d/web-app"), p("cli-tool", "/d/cli-tool")]);
        assert!(l.remove("cli-tool"));
        assert!(!l.remove("cli-tool"), "2 回目は何もしない");
        l.seed(vec![p("web-app", "/d/web-app"), p("cli-tool", "/d/cli-tool")]);
        assert_eq!(l.list(), vec![p("web-app", "/d/web-app")], "seed では戻さない");
        assert_eq!(l.add("/d/cli-tool"), p("cli-tool", "/d/cli-tool"));
        assert_eq!(l.list().len(), 2, "フォルダを足し直すと戻る");
    }
}
