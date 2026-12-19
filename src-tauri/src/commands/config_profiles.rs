use asterism_adapter_config_fs::{
    context::ConfigContext,
    profiles::{current_profile, list_profiles, read_choice},
};
use serde::Serialize;
use tauri::State;

use crate::state::AppState;

/// 設定プロファイルの一覧と、どれを使っているか。
#[derive(Serialize)]
pub struct ProfileInfo {
    names: Vec<String>,
    /// この文脈で使っているもの
    current: String,
    /// 今のプロファイル（profiles.toml の active。リポジトリの結び付けを除く）
    active: String,
    /// この文脈のリポジトリに結び付けたもの
    repo: Option<String>,
}

#[tauri::command]
pub fn config_profiles(state: State<'_, AppState>, ctx: ConfigContext) -> ProfileInfo {
    let choice = read_choice(&state.paths);
    let repo = ctx.repo_root.as_ref().and_then(|r| choice.repos.get(&r.to_string_lossy().into_owned()).cloned());
    ProfileInfo {
        names: list_profiles(&state.paths),
        current: current_profile(&state.paths, &ctx),
        active: choice.active.unwrap_or_else(|| "default".into()),
        repo,
    }
}
