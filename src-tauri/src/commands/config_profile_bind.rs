use asterism_adapter_config_fs::{context::ConfigContext, profiles::bind_repo};
use tauri::State;

use crate::state::AppState;

/// 文脈のリポジトリに設定プロファイルを結び付ける（name が None なら外す）。
#[tauri::command]
pub fn config_profile_bind(state: State<'_, AppState>, ctx: ConfigContext, name: Option<String>) -> Result<(), String> {
    let root = ctx.repo_root.ok_or("プロジェクトのフォルダが見つかりません")?;
    bind_repo(&state.paths, &root.to_string_lossy(), name.as_deref()).map_err(|e| e.to_string())
}
