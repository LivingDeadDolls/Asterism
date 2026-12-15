use serde::Serialize;
use tauri::State;

use crate::{demo, state::AppState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoRepo {
    name: String,
    root: String,
}

#[tauri::command]
pub fn demo_repos(state: State<'_, AppState>) -> Vec<DemoRepo> {
    demo::REPOS
        .iter()
        .map(|name| DemoRepo { name: name.to_string(), root: demo::root(&state.paths, name).display().to_string() })
        .collect()
}
