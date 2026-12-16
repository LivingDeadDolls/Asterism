use asterism_adapter_macos::open_url::open_url as open;

/// URL を既定のブラウザで開く（http・https だけ。検査は crate 側）。
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    open(&url)
}
