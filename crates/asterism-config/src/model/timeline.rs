use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThoughtDisplay {
    /// 折りたたんで表示
    #[default]
    Collapsed,
    /// 展開して表示
    Expanded,
    /// 表示しない
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolCallDisplay {
    /// 簡潔
    #[default]
    Compact,
    /// 詳細
    Detailed,
}

/// タイムライン
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Timeline {
    /// 画面に保持するイベントの上限です（セッションごと）。古いものは保存先から読み直します。
    #[schemars(title = "保持するイベント数")]
    pub max_events_in_memory: u32,
    /// 思考の表示
    #[schemars(title = "思考の表示")]
    pub thoughts: ThoughtDisplay,
    /// ツール呼び出しの表示
    #[schemars(title = "ツール呼び出しの表示")]
    pub tool_calls: ToolCallDisplay,
    /// タイムラインの最大幅です（px）。0 にすると制限しません。
    #[schemars(title = "最大幅")]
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
