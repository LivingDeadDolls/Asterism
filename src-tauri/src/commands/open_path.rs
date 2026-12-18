use std::path::PathBuf;

use asterism_adapter_macos::open_path::open_path as open;

/// ファイルを既定のテキストエディタで開く・フォルダと `reveal` は Finder で選んで出す。検査は crate 側。
#[tauri::command]
pub fn open_path(path: PathBuf, reveal: bool) -> Result<(), String> {
    open(&path, reveal)
}
