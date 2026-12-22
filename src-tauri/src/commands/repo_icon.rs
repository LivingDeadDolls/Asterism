use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot};
use asterism_adapter_repo_fs::icon::find_icon;
use tauri::State;

use crate::state::AppState;

/// リポジトリのアイコン（data URL か GitHub のアバターの URL）。探す順は asterism-adapter-repo-fs の `find_icon`。
// git を呼ぶので、メインスレッドで待たない
#[tauri::command(async)]
pub fn repo_icon(state: State<'_, AppState>, ctx: ConfigContext) -> Option<String> {
    let root = ctx.repo_root.clone()?;
    let configured = load_snapshot(&state.paths, &ctx).config.project.icon;
    find_icon(&root, configured.as_deref())
}
