use std::path::PathBuf;

use asterism_adapter_repo_fs::git::current_branch;

/// プロジェクトの今のブランチ名。git でなければ null。
#[tauri::command]
pub fn repo_branch(root: PathBuf) -> Option<String> {
    current_branch(&root)
}
