use std::path::Path;

use asterism_adapter_config_fs::backgrounds::import_background;
use tauri::State;

use crate::state::AppState;

/// 選んだ画像を Asterism のホームの `backgrounds/` にコピーし、`appearance.translucency.image` に書く名前を返す。
// 大きな GIF を読むので、メインスレッドで待たない
#[tauri::command(async)]
pub fn background_import(state: State<'_, AppState>, path: String) -> Result<String, String> {
    import_background(&state.paths, Path::new(&path))
}
