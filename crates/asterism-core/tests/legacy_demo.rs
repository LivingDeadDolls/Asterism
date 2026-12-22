//! 前の版のデモ（`<home>/demo/` の下のプロジェクト）を、そのタスクごと一覧から外す。

use std::path::Path;

use asterism_core::{core::Core, legacy_demo::remove_from_projects};
use serde_json::json;

fn names(core: &Core, id: &str, key: &str) -> Vec<String> {
    let list = core.run(id, json!({})).unwrap();
    list.as_array().unwrap().iter().map(|v| v[key].as_str().unwrap().to_string()).collect()
}

#[test]
fn demo_projects_and_their_tasks_go_away_but_others_stay() {
    let core = Core::new();
    let projects = json!({"projects": [
        {"name": "web-app", "root": "/h/.asterism/demo/web-app"},
        {"name": "cli-tool", "root": "/h/.asterism/demo/cli-tool"},
        {"name": "mine", "root": "/h/src/mine"},
    ]});
    core.run("project.seed", projects).unwrap();
    for (project, title) in [("web-app", "a"), ("cli-tool", "b"), ("mine", "c")] {
        core.run("task.add", json!({"project": project, "title": title})).unwrap();
    }

    remove_from_projects(Path::new("/h/.asterism"), &core);

    assert_eq!(names(&core, "project.list", "name"), vec!["mine"]);
    assert_eq!(names(&core, "task.list", "project"), vec!["mine"]);
    // 2 回目は何もしない
    remove_from_projects(Path::new("/h/.asterism"), &core);
    assert_eq!(names(&core, "project.list", "name"), vec!["mine"]);
}
