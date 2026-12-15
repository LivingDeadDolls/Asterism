use std::sync::{Arc, Mutex};

use asterism_adapter_config_fs::{paths::ConfigPaths, seen::SeenContents};
use asterism_core::core::Core;
use notify::RecommendedWatcher;

pub struct AppState {
    pub paths: ConfigPaths,
    pub seen: Arc<SeenContents>,
    /// 状態の持ち主。画面（Tauri コマンド）と CLI（ソケット）の両方がここにつなぐ
    pub core: Arc<Core>,
    watcher: Mutex<Option<RecommendedWatcher>>,
}

impl AppState {
    pub fn new(paths: ConfigPaths) -> Self {
        Self { paths, seen: Arc::default(), core: Arc::new(Core::new()), watcher: Mutex::new(None) }
    }

    /// 監視はハンドルを持っている間だけ続くので、アプリが生きている間ここで持つ。
    pub fn keep_watcher(&self, watcher: RecommendedWatcher) {
        *self.watcher.lock().expect("lock") = Some(watcher);
    }
}
