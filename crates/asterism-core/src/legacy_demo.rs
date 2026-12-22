//! 前の版が最初から入れていたデモ（`<home>/demo/` の web-app・cli-tool）を、プロジェクトの一覧から外す。
//! フォルダは消さない（中に利用者が何かを置いているかもしれないため）。起動のたびに呼ぶ（無ければ何もしない）。

use std::path::Path;

use crate::core::Core;
use serde_json::{Value, json};

pub fn remove_from_projects(home: &Path, core: &Core) {
    let demo = home.join("demo");
    let list = |id| core.run(id, json!({})).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
    let str_of = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    for project in list("project.list") {
        if !Path::new(&str_of(&project, "root")).starts_with(&demo) {
            continue;
        }
        let name = str_of(&project, "name");
        // そのタスクも消す（同じ名前のプロジェクトを後から足したときに、デモのタスクが出てこないように）
        for task in list("task.list").iter().filter(|t| str_of(t, "project") == name) {
            let _ = core.run("task.remove", json!({ "task": str_of(task, "id") }));
        }
        let _ = core.run("project.remove", json!({ "project": name }));
    }
}
