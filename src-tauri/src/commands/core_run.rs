use asterism_kernel::error::CommandError;
use serde_json::Value;
use tauri::State;

use crate::state::AppState;

/// core のコマンドを実行する。変化はイベント（`core-event`）で全ウィンドウに届く。
/// メインスレッドでは動かさない（対応済みにしたときの片付けなど、受け手が git を呼ぶことがあるため。K53）。
/// 画面が続けて送った操作（並べ替え・対応済みなど）の順は、画面の adapter（`TauriCoreAdapter`）が 1 つずつ送って守る。
#[tauri::command(async)]
pub fn core_run(state: State<'_, AppState>, id: String, args: Value) -> Result<Value, CommandError> {
    state.core.run(&id, args)
}

/// 時間のかかる core のコマンド（git・gh を呼ぶ `worktree.*`・`scm.*`・`forge.*`）。メインスレッドで待たないよう別のスレッドで動かす。
/// 呼ぶ側は結果を待ってから次を送ること（`core_run` との順は保証しない）。
#[tauri::command(async)]
pub fn core_run_slow(state: State<'_, AppState>, id: String, args: Value) -> Result<Value, CommandError> {
    state.core.run(&id, args)
}
