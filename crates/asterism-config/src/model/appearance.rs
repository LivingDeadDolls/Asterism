use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
}

/// サイドバーで 1 行に収まらないタスク名の見せ方
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TitleOverflow {
    /// 末尾を「…」で省略する
    #[default]
    Ellipsis,
    /// マウスを乗せている間、横にスライドして続きを見せる
    Slide,
}

/// 外観
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    /// テーマ
    pub theme: ThemeMode,
    /// アクセント色（CSS の色）
    pub accent: String,
    /// 表示密度
    pub density: Density,
    /// UI のフォント
    pub font_ui: String,
    /// 等幅フォント
    pub font_mono: String,
    /// 基本の文字サイズ（px）
    pub font_size: u8,
    /// UI 全体の拡大率
    pub ui_zoom: f64,
    /// 長いタスク名の見せ方（サイドバー）
    pub task_title_overflow: TitleOverflow,
    /// CSS 変数の上書き。例: `{ "--background" = "#101418" }`
    pub colors: BTreeMap<String, String>,
    /// 追加で読み込むユーザー CSS のパス
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_css: Option<String>,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            accent: "#5eead4".into(),
            density: Density::Comfortable,
            font_ui: "-apple-system, BlinkMacSystemFont, 'Hiragino Sans', sans-serif".into(),
            font_mono: "'SF Mono', Menlo, monospace".into(),
            font_size: 13,
            ui_zoom: 1.0,
            task_title_overflow: TitleOverflow::Ellipsis,
            colors: BTreeMap::new(),
            custom_css: None,
        }
    }
}
