use asterism_adapter_config_fs::{context::ConfigContext, edit::set_value};
use asterism_kernel::layer::Layer;
use tauri::State;

use crate::state::AppState;

/// 指定した階層のファイルの 1 キーを書き換える。`value` が null なら消して下の階層に戻す。
#[tauri::command]
pub fn config_set(
    state: State<'_, AppState>,
    layer: Layer,
    ctx: ConfigContext,
    key: Vec<String>,
    value: Option<serde_json::Value>,
    // 画面が読んだときのファイルの版（番号で配列の要素を書くときに照合する）
    version: Option<String>,
) -> Result<(), String> {
    let file = state.paths.file_for(layer, &ctx).ok_or("この階層のファイルを決められません")?;
    let written = set_value(&file, &key, value.as_ref(), version.as_deref()).map_err(|e| e.to_string())?;
    state.seen.update(&file, &written);
    Ok(())
}
