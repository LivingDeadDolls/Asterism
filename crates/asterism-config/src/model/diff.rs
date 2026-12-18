use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DiffStyle {
    /// 1 列（unified）
    #[default]
    Unified,
    /// 左右に並べる（split）
    Split,
}

/// Diff
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Diff {
    #[schemars(title = "表示の形")]
    pub style: DiffStyle,
    #[schemars(title = "空白の違いを無視する")]
    pub ignore_whitespace: bool,
    #[schemars(title = "折り返す")]
    pub wrap: bool,
    /// 変更の前後に表示する行数
    #[schemars(title = "前後の行数")]
    pub context_lines: u8,
    /// 変更のない範囲を折りたたむ
    #[schemars(title = "変更のない範囲を折りたたむ")]
    pub collapse_unchanged: bool,
    /// 外部の diff ツールで開くコマンド。例: `"difft {left} {right}"`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "外部の diff ツール")]
    pub external_tool: Option<String>,
}

impl Default for Diff {
    fn default() -> Self {
        Self {
            style: DiffStyle::Unified,
            ignore_whitespace: false,
            wrap: false,
            context_lines: 3,
            collapse_unchanged: true,
            external_tool: None,
        }
    }
}
