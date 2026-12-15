use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::seen::SeenContents;

/// 設定ファイルの変更を監視する。エディタは rename で保存するので、ファイルではなくディレクトリを見る。
/// 内容が変わったときだけ `on_change` を呼ぶ（自分で書いた内容は `seen` に記録済みなので呼ばない）。
pub fn watch_config(
    dirs: &[(PathBuf, RecursiveMode)],
    seen: Arc<SeenContents>,
    on_change: impl Fn(&Path) + Send + 'static,
) -> notify::Result<RecommendedWatcher> {
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        let Ok(event) = res else { return };
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        for path in event.paths.iter().filter(|p| p.extension().is_some_and(|e| e == "toml")) {
            let content = std::fs::read_to_string(path).unwrap_or_default();
            if seen.update(path, &content) {
                on_change(path);
            }
        }
    })?;
    for (dir, mode) in dirs {
        std::fs::create_dir_all(dir)?;
        watcher.watch(dir, *mode)?;
    }
    Ok(watcher)
}
