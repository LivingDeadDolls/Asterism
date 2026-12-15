/// この PC で git コマンドが使えるか。
#[tauri::command]
pub fn git_available() -> bool {
    asterism_adapter_repo_fs::git::git_available()
}
