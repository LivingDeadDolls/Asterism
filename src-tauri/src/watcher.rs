use std::{
    collections::BTreeSet,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use asterism_adapter_config_fs::watch::watch_config;
use asterism_core::core::Core;
use asterism_kernel::event::Event;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use crate::state::AppState;

pub const CONFIG_CHANGED: &str = "config://changed";

/// 設定ファイルが外から変わったら、フロントに `config://changed` を送る。
/// ASTERISM_HOME の下に加えて、登録したプロジェクトのフォルダ（リポジトリの `.asterism.toml`）も見る。プロジェクトの追加・削除に追いつく
pub fn start(app: AppHandle, state: &AppState) -> notify::Result<Arc<Mutex<RecommendedWatcher>>> {
    let dirs = vec![
        (state.paths.home.clone(), RecursiveMode::NonRecursive),
        (state.paths.tasks_dir(), RecursiveMode::Recursive),
        (state.paths.themes_dir(), RecursiveMode::NonRecursive),
        (state.paths.profiles_dir(), RecursiveMode::NonRecursive),
    ];
    let watcher = Arc::new(Mutex::new(watch_config(&dirs, state.seen.clone(), move |path| {
        let _ = app.emit(CONFIG_CHANGED, path.display().to_string());
    })?));
    let repos = Arc::new(Repos { watcher: watcher.clone(), core: state.core.clone(), watched: Mutex::default() });
    repos.sync();
    state.core.subscribe(Arc::new(move |e| {
        if matches!(e, Event::ProjectsChanged) {
            repos.sync();
        }
    }));
    Ok(watcher)
}

/// 見ているプロジェクトのフォルダ
struct Repos {
    watcher: Arc<Mutex<RecommendedWatcher>>,
    core: Arc<Core>,
    watched: Mutex<BTreeSet<PathBuf>>,
}

impl Repos {
    /// core のプロジェクトの一覧に合わせて、見るフォルダを足し引きする（無いフォルダは見ない）
    fn sync(&self) {
        let Ok(list) = self.core.run("project.list", json!({})) else { return };
        let roots: BTreeSet<PathBuf> = list
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| p.get("root").and_then(Value::as_str).map(PathBuf::from))
            .filter(|p| p.is_dir())
            .collect();
        let mut watched = self.watched.lock().unwrap_or_else(|e| e.into_inner());
        let mut watcher = self.watcher.lock().unwrap_or_else(|e| e.into_inner());
        for gone in watched.difference(&roots).cloned().collect::<Vec<_>>() {
            let _ = watcher.unwatch(&gone);
            watched.remove(&gone);
        }
        for root in roots.difference(&watched.clone()) {
            match watcher.watch(root, RecursiveMode::NonRecursive) {
                Ok(()) => {
                    watched.insert(root.clone());
                }
                Err(e) => eprintln!("asterism: {} の設定の変更を見られません: {e}", root.display()),
            }
        }
    }
}
