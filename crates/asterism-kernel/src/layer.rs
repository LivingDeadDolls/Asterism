use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 設定の階層。後のものほど優先される。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    Default,
    Global,
    Repo,
    Task,
}

impl Layer {
    /// 合成するときの順番（弱い → 強い）。
    pub const ORDER: [Layer; 4] = [Layer::Default, Layer::Global, Layer::Repo, Layer::Task];
}
