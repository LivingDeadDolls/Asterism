use std::path::PathBuf;

use asterism_repo_fs::git::init_repo;

/// プロジェクトのフォルダで git init する（コミットはしない）。
#[tauri::command]
pub fn repo_git_init(root: PathBuf) -> Result<(), String> {
    init_repo(&root)
}
