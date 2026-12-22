use asterism_adapter_config_fs::{context::ConfigContext, edit::set_value};
use asterism_kernel::layer::Layer;
use tauri::{AppHandle, Emitter, State};

use crate::{state::AppState, watcher::CONFIG_CHANGED};

/// 指定した階層のファイルの 1 キーを書き換える。`value` が null なら消して下の階層に戻す。
#[tauri::command]
pub fn config_set(
    app: AppHandle,
    state: State<'_, AppState>,
    layer: Layer,
    ctx: ConfigContext,
    key: Vec<String>,
    value: Option<serde_json::Value>,
    // 画面が読んだときのファイルの版（番号で配列の要素を書くとき・配列ごと書き戻すときに照合する）
    version: Option<String>,
) -> Result<(), String> {
    let file = state.paths.file_for(layer, &ctx).ok_or("この階層のファイルを決められません")?;
    let written = set_value(&file, &key, value.as_ref(), version.as_deref()).map_err(|e| e.to_string())?;
    state.seen.update(&file, &written);
    // ほかのウィンドウにも読み直させる（自分で書いた内容は監視が知らせないので、ここで送る）
    let _ = app.emit(CONFIG_CHANGED, file.display().to_string());
    Ok(())
}
