use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThoughtDisplay {
    #[default]
    Collapsed,
    Expanded,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolCallDisplay {
    #[default]
    Compact,
    Detailed,
}

/// タイムライン
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Timeline {
    /// 画面に保持するイベントの上限（セッションごと）。古いものは保存先から読み直す
    pub max_events_in_memory: u32,
    /// 思考の表示
    pub thoughts: ThoughtDisplay,
    /// ツール呼び出しの表示
    pub tool_calls: ToolCallDisplay,
    /// タイムラインの最大幅（px、0 で制限なし）
    pub max_width: u32,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            max_events_in_memory: 500,
            thoughts: ThoughtDisplay::Collapsed,
            tool_calls: ToolCallDisplay::Compact,
            max_width: 860,
        }
    }
}
