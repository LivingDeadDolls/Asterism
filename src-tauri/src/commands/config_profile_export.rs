use asterism_adapter_config_fs::profiles::export_profile;
use tauri::State;

use crate::state::AppState;

/// 設定プロファイルのファイルの中身（書き出し・共有用）。
#[tauri::command]
pub fn config_profile_export(state: State<'_, AppState>, name: String) -> Result<String, String> {
    export_profile(&state.paths, &name).map_err(|e| e.to_string())
}
