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

/// タスクのカードの 2 行目に出す項目
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CardMeta {
    /// 紐付いた Issue
    Issue,
    /// Issue に紐付いたブランチ
    Branch,
    /// 今のブランチの PR の状態（ソース管理の区画で読んだ・作ったもの）
    Pr,
    /// 承認待ちの印
    Approval,
}

/// ファイルアイコンのテーマ（組み込みのものから選ぶ）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileIcons {
    /// 種類ごとに形と色を変える
    #[default]
    Colored,
    /// 形だけ変え、色は文字と同じ
    Monochrome,
    /// アイコンを出さない
    None,
}

/// 配色テーマ 1 つへの上書き
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeOverride {
    /// そのテーマの CSS 変数の上書き
    pub colors: BTreeMap<String, String>,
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
    /// タスクのカードの 2 行目に出す項目と、その順。空なら 2 行目を出さない
    pub task_card_meta: Vec<CardMeta>,
    /// 配色テーマ（`~/.asterism/themes/<名前>.toml` の名前）。省略すると組み込みの配色
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_theme: Option<String>,
    /// テーマごとの上書き。キーはテーマの名前。例: `[appearance.theme_overrides.solarized.colors]`
    pub theme_overrides: BTreeMap<String, ThemeOverride>,
    /// エクスプローラーのファイルアイコン
    pub file_icons: FileIcons,
    /// CSS 変数の上書き（どのテーマにも効く。テーマとテーマごとの上書きより強い）。例: `{ "--a-bg" = "#101418" }`。
    /// 変数: `--a-bg`・`--a-panel`・`--a-raised`・`--a-fg`・`--a-muted`・`--a-border`・`--a-warn`・`--a-ok`・`--a-err`・`--a-info`
    pub colors: BTreeMap<String, String>,
    /// 追加で読み込むユーザー CSS のパス（拡張子は .css。`~/` で始めるとホームから、相対パスは ASTERISM_HOME から）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_css: Option<String>,
    /// メニューバーにアイコン（トレイ）を出す。承認待ちの数と、承認待ちのエージェントの一覧（押すとそのタスクへ）
    pub tray: bool,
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
            task_card_meta: vec![CardMeta::Issue, CardMeta::Branch, CardMeta::Pr, CardMeta::Approval],
            color_theme: None,
            theme_overrides: BTreeMap::new(),
            file_icons: FileIcons::Colored,
            colors: BTreeMap::new(),
            custom_css: None,
            tray: true,
        }
    }
}
