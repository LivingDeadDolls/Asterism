use asterism_adapter_config_fs::watch::watch_config;
use notify::{RecommendedWatcher, RecursiveMode};
use tauri::{AppHandle, Emitter};

use crate::{demo, state::AppState};

pub const CONFIG_CHANGED: &str = "config://changed";

/// 設定ファイルが外から変わったら、フロントに `config://changed` を送る。
pub fn start(app: AppHandle, state: &AppState) -> notify::Result<RecommendedWatcher> {
    let mut dirs = vec![
        (state.paths.home.clone(), RecursiveMode::NonRecursive),
        (state.paths.tasks_dir(), RecursiveMode::Recursive),
        (state.paths.themes_dir(), RecursiveMode::NonRecursive),
        (state.paths.profiles_dir(), RecursiveMode::NonRecursive),
    ];
    dirs.extend(demo::REPOS.iter().map(|r| (demo::root(&state.paths, r), RecursiveMode::NonRecursive)));
    watch_config(&dirs, state.seen.clone(), move |path| {
        let _ = app.emit(CONFIG_CHANGED, path.display().to_string());
    })
}
