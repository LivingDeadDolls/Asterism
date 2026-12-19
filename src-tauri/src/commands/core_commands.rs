use asterism_kernel::command::CommandSpec;
use tauri::State;

use crate::state::AppState;

/// core に登録されているコマンドの説明（画面はこれを中継として登録簿に載せる）。
#[tauri::command]
pub fn core_commands(state: State<'_, AppState>) -> Vec<CommandSpec> {
    state.core.specs()
}
