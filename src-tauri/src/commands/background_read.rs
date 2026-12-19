use asterism_adapter_config_fs::backgrounds::read_background;
use tauri::{State, ipc::Response};

use crate::state::AppState;

/// `backgrounds/` の画像の中身をバイト列のまま返す（JSON にしない。画面は Blob の URL にして出す）。
#[tauri::command(async)]
pub fn background_read(state: State<'_, AppState>, name: String) -> Result<Response, String> {
    read_background(&state.paths, &name).map(Response::new).ok_or_else(|| format!("背景画像 {name} を読み込めません"))
}
