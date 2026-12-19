use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot};
use asterism_adapter_repo_fs::icon::find_icon;
use tauri::State;

use crate::state::AppState;

/// リポジトリのアイコン（data URL）。設定の `project.icon` があればそれ、なければ自動で探す。
#[tauri::command]
pub fn repo_icon(state: State<'_, AppState>, ctx: ConfigContext) -> Option<String> {
    let root = ctx.repo_root.clone()?;
    let configured = load_snapshot(&state.paths, &ctx).config.project.icon;
    find_icon(&root, configured.as_deref())
}
