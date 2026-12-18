use std::path::PathBuf;

use asterism_adapter_macos::open_path::open_path as open;

/// ファイルを既定のアプリで開く・Finder で出す（`reveal`）。検査は crate 側。
#[tauri::command]
pub fn open_path(path: PathBuf, reveal: bool) -> Result<(), String> {
    open(&path, reveal)
}
