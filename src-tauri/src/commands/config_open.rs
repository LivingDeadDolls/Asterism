use asterism_adapter_config_fs::{atomic::atomic_write, context::ConfigContext};
use asterism_kernel::layer::Layer;
use tauri::State;

use crate::state::AppState;

/// 階層のファイルを既定のエディタで開く（なければ空で作る）。
#[tauri::command]
pub fn config_open(state: State<'_, AppState>, layer: Layer, ctx: ConfigContext) -> Result<String, String> {
    let file = state.paths.file_for(layer, &ctx).ok_or("この階層のファイルを決められません")?;
    if !file.exists() {
        atomic_write(&file, "").map_err(|e| e.to_string())?;
    }
    std::process::Command::new("open").arg("-t").arg(&file).spawn().map_err(|e| e.to_string())?;
    Ok(file.display().to_string())
}
