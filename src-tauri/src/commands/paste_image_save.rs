use asterism_adapter_macos::paste_image::save_pasted_image;
use tauri::{
    State,
    ipc::{InvokeBody, Request},
};

use crate::state::AppState;

/// ターミナルに貼り付けた画像を `<ASTERISM_HOME>/pastes/` に保存し、そのパスを返す（ワークツリーの外に置く）。
/// 画像はバイト列のまま（JSON にしない）、種類はヘッダー `x-mime` で受ける。
#[tauri::command]
pub fn paste_image_save(state: State<'_, AppState>, request: Request<'_>) -> Result<String, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("画像のバイト列がありません".into());
    };
    let mime = request.headers().get("x-mime").and_then(|v| v.to_str().ok()).unwrap_or_default();
    let path = save_pasted_image(&state.paths.home.join("pastes"), bytes, mime)?;
    Ok(path.display().to_string())
}
