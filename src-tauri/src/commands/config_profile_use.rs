use asterism_adapter_config_fs::profiles::use_profile;
use tauri::State;

use crate::state::AppState;

/// 今の設定プロファイルを変える（profiles.toml を書く。監視が拾って全ウィンドウが設定を読み直す）。
#[tauri::command]
pub fn config_profile_use(state: State<'_, AppState>, name: String) -> Result<(), String> {
    use_profile(&state.paths, &name).map_err(|e| e.to_string())
}
