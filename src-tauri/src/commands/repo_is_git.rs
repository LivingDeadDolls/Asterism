use std::path::PathBuf;

use asterism_adapter_repo_fs::git::is_git_work_tree;

/// プロジェクトのフォルダが git で管理されているか。
#[tauri::command]
pub fn repo_is_git(root: PathBuf) -> bool {
    is_git_work_tree(&root)
}
