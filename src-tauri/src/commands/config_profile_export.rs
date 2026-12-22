use asterism_adapter_config_fs::profiles::{list_profiles, profile_file};
use tauri::State;

use crate::state::AppState;

/// 設定プロファイルのファイルの中身（書き出し・共有用）。
#[tauri::command]
pub fn config_profile_export(state: State<'_, AppState>, name: String) -> Result<String, String> {
    if !list_profiles(&state.paths).contains(&name) {
        return Err(format!("プロファイル {name} はありません"));
    }
    Ok(std::fs::read_to_string(profile_file(&state.paths, &name)).unwrap_or_default())
}
