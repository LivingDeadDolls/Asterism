use asterism_adapter_config_fs::themes::read_custom_css;
use tauri::State;

use crate::state::AppState;

/// `appearance.custom_css` のファイルの中身（.css でない・読めないときは None）。
#[tauri::command]
pub fn custom_css_read(state: State<'_, AppState>, path: String) -> Option<String> {
    read_custom_css(&state.paths, &path)
}
