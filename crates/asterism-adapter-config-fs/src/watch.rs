use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::seen::SeenContents;

/// 設定ファイルの変更を監視する。エディタは rename で保存するので、ファイルではなくディレクトリを見る。
/// 内容が変わったときだけ `on_change` を呼ぶ（自分で書いた内容は `seen` に記録済みなので呼ばない）。
/// `files` は、拡張子にかかわらず見るファイル（設定ファイルのリンク先。拡張子の無い dotfiles もある）。あとから足せる
pub fn watch_config(
    dirs: &[(PathBuf, RecursiveMode)],
    files: Arc<Mutex<BTreeSet<PathBuf>>>,
    seen: Arc<SeenContents>,
    on_change: impl Fn(&Path) + Send + 'static,
) -> notify::Result<RecommendedWatcher> {
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        let Ok(event) = res else { return };
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        // 設定とテーマ（.toml）と、ユーザー CSS（.css。見ているフォルダに置いたときだけ）
        let named = files.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let wanted = |p: &PathBuf| p.extension().is_some_and(|e| e == "toml" || e == "css") || named.contains(p);
        for path in event.paths.iter().filter(|p| wanted(p)) {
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

#[cfg(test)]
mod tests {
    use std::{sync::mpsc, time::Duration};

    use super::*;

    #[test]
    fn reports_external_edits_but_not_own_writes() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        let seen = Arc::new(SeenContents::default());
        let (tx, rx) = mpsc::channel();
        let _w = watch_config(
            &[(dir.path().to_path_buf(), RecursiveMode::NonRecursive)],
            Arc::default(),
            seen.clone(),
            move |p| {
                let _ = tx.send(p.to_path_buf());
            },
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(300)); // FSEvents の監視開始を待つ

        // アプリ自身の書き込み（内容を seen に記録してから書く）は通知しない
        seen.update(&file, "a = 1\n");
        std::fs::write(&file, "a = 1\n").unwrap();
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_err(), "自分の書き込みで通知された");

        std::fs::write(&file, "a = 2\n").unwrap();
        let got = rx.recv_timeout(Duration::from_secs(5)).expect("外からの変更が通知されない");
        assert_eq!(got.file_name(), file.file_name());
    }
}
