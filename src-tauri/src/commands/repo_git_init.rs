use std::path::PathBuf;

use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot};
use asterism_adapter_repo_fs::git::{init_repo, initial_commit};
use tauri::State;

use crate::state::AppState;

/// プロジェクトのフォルダで git init する。設定 `project.initial_commit`（このリポジトリの設定まで見る）が true なら、空の最初のコミットも作る。
#[tauri::command]
pub fn repo_git_init(state: State<'_, AppState>, root: PathBuf) -> Result<(), String> {
    init_repo(&root)?;
    let ctx = ConfigContext { repo_root: Some(root.clone()), ..Default::default() };
    if load_snapshot(&state.paths, &ctx).config.project.initial_commit {
        initial_commit(&root)?;
    }
    Ok(())
}
