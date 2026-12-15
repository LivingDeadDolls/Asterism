use std::sync::{Arc, Mutex};

use asterism_adapter_config_fs::{paths::ConfigPaths, seen::SeenContents};
use notify::RecommendedWatcher;

pub struct AppState {
    pub paths: ConfigPaths,
    pub seen: Arc<SeenContents>,
    watcher: Mutex<Option<RecommendedWatcher>>,
}

impl AppState {
    pub fn new(paths: ConfigPaths) -> Self {
        Self { paths, seen: Arc::default(), watcher: Mutex::new(None) }
    }

    /// 監視はハンドルを持っている間だけ続くので、アプリが生きている間ここで持つ。
    pub fn keep_watcher(&self, watcher: RecommendedWatcher) {
        *self.watcher.lock().expect("lock") = Some(watcher);
    }
}
