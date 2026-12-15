use asterism_kernel::error::CommandError;
use serde_json::Value;
use tauri::State;

use crate::state::AppState;

/// core のコマンドを実行する。変化はイベント（`core-event`）で全ウィンドウに届く。
/// git（ワークツリーの作成・準備のコマンド）は長く走りうるので、メインスレッドで動かさない（`async`）。
#[tauri::command(async)]
pub fn core_run(state: State<'_, AppState>, id: String, args: Value) -> Result<Value, CommandError> {
    state.core.run(&id, args)
}
