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
    let mut dirs = vec![
        (state.paths.home.clone(), RecursiveMode::NonRecursive),
        (state.paths.tasks_dir(), RecursiveMode::Recursive),
        (state.paths.themes_dir(), RecursiveMode::NonRecursive),
        (state.paths.profiles_dir(), RecursiveMode::NonRecursive),
    ];
    // グローバルの設定・プロファイルがリンク（dotfiles など）なら、リンク先のフォルダも見る
    let profiles = std::fs::read_dir(state.paths.profiles_dir())
        .map(|d| d.flatten().map(|e| e.path()).collect::<Vec<_>>())
        .unwrap_or_default();
    // リンク先のファイルそのものも覚える（拡張子が無くても知らせる）
    let targets: Arc<Mutex<BTreeSet<PathBuf>>> = Arc::default();
    for file in std::iter::once(state.paths.global()).chain(profiles) {
        if let Some(target) = link_target(&file) {
            if let Some(dir) = target.parent().map(PathBuf::from).filter(|d| !dirs.iter().any(|(w, _)| w == d)) {
                dirs.push((dir, RecursiveMode::NonRecursive));
            }
            targets.lock().unwrap_or_else(|e| e.into_inner()).insert(target);
        }
    }
    let watcher = Arc::new(Mutex::new(watch_config(&dirs, targets.clone(), state.seen.clone(), move |path| {
        let _ = app.emit(CONFIG_CHANGED, path.display().to_string());
    })?));
    let fixed = dirs.into_iter().map(|(d, _)| d).collect();
    let repos = Arc::new(Repos {
        watcher: watcher.clone(),
        core: state.core.clone(),
        watched: Mutex::default(),
        targets,
        fixed,
    });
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
    /// 拡張子にかかわらず見るファイル（リンク先）。watch_config と共有する
    targets: Arc<Mutex<BTreeSet<PathBuf>>>,
    /// 起動のときから見ているフォルダ（ASTERISM_HOME・設定のリンク先など）。同じフォルダのプロジェクトを外しても見続ける
    fixed: BTreeSet<PathBuf>,
}

impl Repos {
    /// core のプロジェクトの一覧に合わせて、見るフォルダを足し引きする（無いフォルダは見ない）
    fn sync(&self) {
        let Ok(list) = self.core.run("project.list", json!({})) else { return };
        let projects: Vec<PathBuf> = list
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| p.get("root").and_then(Value::as_str).map(PathBuf::from))
            .filter(|p| p.is_dir())
            .collect();
        // プロジェクトのフォルダと、その .asterism.toml がリンクならリンク先のフォルダ（リンク先のファイルも覚える）
        let linked: Vec<PathBuf> = projects.iter().filter_map(|p| link_target(&p.join(".asterism.toml"))).collect();
        self.targets.lock().unwrap_or_else(|e| e.into_inner()).extend(linked.iter().cloned());
        let roots: BTreeSet<PathBuf> = projects
            .iter()
            .cloned()
            .chain(linked.iter().filter_map(|t| t.parent().map(PathBuf::from)))
            .filter(|r| !self.fixed.contains(r))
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

/// 設定ファイルがリンクなら、リンク先のファイル（リンクでなければ・先が無ければ None）
fn link_target(file: &std::path::Path) -> Option<PathBuf> {
    let meta = std::fs::symlink_metadata(file).ok()?;
    if !meta.file_type().is_symlink() {
        return None;
    }
    std::fs::canonicalize(file).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_in_a_folder_watched_from_the_start_does_not_take_over_its_watch() {
        let dir = tempfile::tempdir().unwrap();
        let fixed = dir.path().canonicalize().unwrap();
        let watcher = notify::recommended_watcher(|_: notify::Result<notify::Event>| {}).unwrap();
        let repos = Repos {
            watcher: Arc::new(Mutex::new(watcher)),
            core: Arc::new(Core::new()),
            watched: Mutex::default(),
            targets: Arc::default(),
            fixed: BTreeSet::from([fixed.clone()]),
        };
        repos.core.run("project.add", json!({ "root": fixed.to_string_lossy() })).unwrap();
        repos.sync();
        // プロジェクトの足し引きで見るもの（watched）に入れない。入れると、外したときに起動のときからの監視まで外す
        assert!(repos.watched.lock().unwrap().is_empty());
    }
}
