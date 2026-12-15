use std::path::PathBuf;

use serde::Deserialize;

/// どのリポジトリ・タスクの設定を読むか。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigContext {
    pub repo_root: Option<PathBuf>,
    pub repo_name: Option<String>,
    pub task: Option<String>,
    /// 開いているタスクのエージェント。あれば `agents.profiles.<名前>.overrides` を重ねる
    #[serde(default)]
    pub agent: Option<String>,
    /// 使う設定プロファイル（CLI の --profile）。省略すると profiles.toml の選択
    #[serde(default)]
    pub profile: Option<String>,
}
