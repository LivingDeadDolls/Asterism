use std::time::SystemTime;

use asterism_adapter_macos::crash::{Crash, dir, list, reveal, save};
use tauri::State;

use crate::state::AppState;

/// 画面の捕まえていないエラーを `crashes/` に書く（外へは送らない）。
#[tauri::command]
pub fn crash_report(state: State<'_, AppState>, message: String, stack: String) -> Result<(), String> {
    let crash = Crash { origin: "ui", version: env!("CARGO_PKG_VERSION"), message: &message, trace: &stack };
    save(&dir(&state.paths.home), &crash, SystemTime::now()).map(drop).map_err(|e| e.to_string())
}

/// 書いたクラッシュのファイル名（古い順）。
#[tauri::command]
pub fn crash_list(state: State<'_, AppState>) -> Vec<String> {
    list(&dir(&state.paths.home))
}

/// `crashes/` を Finder で開く。
#[tauri::command]
pub fn crash_open(state: State<'_, AppState>) -> Result<(), String> {
    reveal(&dir(&state.paths.home))
}
