use std::path::PathBuf;

use tauri::State;

use crate::state::AppState;

/// 設定に書いたパス（`~/.asterism/...`・`~/...`・絶対パス）を絶対パスにする。`~/.asterism` は ASTERISM_HOME。
#[tauri::command]
pub fn path_resolve(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    state
        .paths
        .expand_user_path(&path, home.as_deref())
        .map(|p| p.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{path} を絶対パスに変換できません（~/ か / で始めてください）"))
}
