use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot};
use asterism_approval::{decision::Decision, request::PermissionRequest};
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn approval_decide(state: State<'_, AppState>, ctx: ConfigContext, request: PermissionRequest) -> Decision {
    asterism_core::approval::decide(&load_snapshot(&state.paths, &ctx), &request)
}
