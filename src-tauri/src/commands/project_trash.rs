use std::path::PathBuf;

use asterism_adapter_repo_fs::trash::move_to_trash;

/// プロジェクトのフォルダをゴミ箱に移す。消してよいパスかは crate 側で確かめる。
#[tauri::command]
pub fn project_trash(path: PathBuf) -> Result<(), String> {
    move_to_trash(&path)
}
