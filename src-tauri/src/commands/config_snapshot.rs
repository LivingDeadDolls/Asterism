use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot};
use asterism_config::snapshot::ConfigSnapshot;
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn config_snapshot(state: State<'_, AppState>, ctx: ConfigContext) -> ConfigSnapshot {
    load_snapshot(&state.paths, &ctx)
}
