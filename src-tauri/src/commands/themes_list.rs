use asterism_adapter_config_fs::themes::list_themes;
use asterism_config::theme::ThemeFile;
use tauri::State;

use crate::state::AppState;

/// `themes/` の配色テーマの一覧（読めないファイルは飛ばし、stderr に出す）。
#[tauri::command]
pub fn themes_list(state: State<'_, AppState>) -> Vec<ThemeFile> {
    let (themes, warnings) = list_themes(&state.paths);
    for w in warnings {
        eprintln!("asterism: テーマを読めません: {}: {}", w.path, w.message);
    }
    themes
}
