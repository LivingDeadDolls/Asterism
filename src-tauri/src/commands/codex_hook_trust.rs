use tauri::State;

use crate::state::AppState;

/// 画面が Codex に起動の引数で渡すフック（`hooks`）を、確認済みとみなさせる `-c` の値（`hooks.state=…`）。
/// Codex 自身に出させる（asterism-adapter-codex）。出せなければ null（利用者が Codex で 1 回確認する）。
/// 初めての版では app-server を起動して数秒かかるので、メインスレッドで待たない
#[tauri::command(async)]
pub fn codex_hook_trust(state: State<'_, AppState>, hooks: String) -> Option<String> {
    let path = std::env::join_paths(asterism_adapter_pty::which::search_dirs()).ok();
    asterism_adapter_codex::hook_trust(&state.paths.home, path.as_deref(), &hooks)
}
