use std::path::PathBuf;

use serde::Deserialize;

/// どのリポジトリ・タスクの設定を読むか。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigContext {
    pub repo_root: Option<PathBuf>,
    pub repo_name: Option<String>,
    pub task: Option<String>,
}
