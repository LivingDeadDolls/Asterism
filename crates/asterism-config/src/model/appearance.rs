use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    /// システムに合わせる
    #[default]
    System,
    /// ダーク
    Dark,
    /// ライト
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    /// コンパクト
    Compact,
    /// ゆったり
    #[default]
    Comfortable,
}

/// サイドバーで 1 行に収まらないタスク名の表示方法
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TitleOverflow {
    /// 末尾を省略（末尾を「…」にします）
    #[default]
    Ellipsis,
    /// スライドして表示（カーソルを置いている間、横にスライドして続きを表示します）
    Slide,
}

/// タスクカードの 2 行目に表示する項目
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CardMeta {
    /// Issue（関連付けた Issue）
    Issue,
    /// ブランチ（Issue に関連付けたブランチ）
    Branch,
    /// PR（現在のブランチの PR の状態。ソース管理ビューで取得・作成したもの）
    Pr,
    /// 承認待ち（承認待ちのマーク）
    Approval,
}

/// ファイルアイコンのテーマ（組み込みのものから選択）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileIcons {
    /// カラー（種類ごとに形と色を変えます）
    #[default]
    Colored,
    /// モノクロ（形だけを変え、色は文字と同じにします）
    Monochrome,
    /// 表示しない
    None,
}

/// 配色テーマ 1 つへの上書きです。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeOverride {
    /// このテーマの CSS 変数を上書きします。
    #[schemars(title = "色の上書き")]
    pub colors: BTreeMap<String, String>,
}

/// ウィンドウの半透明（すりガラス）と背景画像
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Translucency {
    /// ウィンドウの背景を半透明にし、後ろのデスクトップやほかのウィンドウをぼかして表示します（macOS）。
    #[schemars(title = "半透明にする")]
    pub enabled: bool,
    /// 背景の濃さです（0 で透明、1 で不透明）。設定画面では逆向きの「透明度」として表示します。
    #[schemars(range(min = 0.0, max = 1.0))]
    #[schemars(title = "透明度")]
    pub opacity: f64,
    /// 背景に表示する画像です。「半透明にする」がオンのときに使います。
    /// Asterism のホームの `backgrounds/` にあるファイル名です。空にすると画像を表示しません。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "背景画像")]
    pub image: Option<String>,
    /// 0% で非表示、100% で元の濃さです。
    /// 設定ファイルには 0〜1 で書きます。
    #[schemars(range(min = 0.0, max = 1.0))]
    #[schemars(title = "画像の濃さ")]
    pub image_opacity: f64,
    /// 画像のぼかしの強さです（px）。
    #[schemars(range(min = 0, max = 40))]
    #[schemars(title = "ぼかし")]
    pub image_blur: u8,
}

impl Default for Translucency {
    fn default() -> Self {
        Self { enabled: false, opacity: 0.7, image: None, image_opacity: 0.5, image_blur: 0 }
    }
}

/// 外観
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    #[schemars(title = "外観モード")]
    pub theme: ThemeMode,
    /// CSS の色で指定します。
    #[schemars(title = "アクセント色")]
    pub accent: String,
    /// 表示密度
    #[schemars(title = "表示密度")]
    pub density: Density,
    /// UI のフォント
    #[schemars(title = "UI のフォント")]
    pub font_ui: String,
    /// 等幅フォント
    #[schemars(title = "等幅フォント")]
    pub font_mono: String,
    #[schemars(title = "文字サイズ", extend("x-unit" = "px"))]
    pub font_size: u8,
    #[schemars(title = "拡大率")]
    pub ui_zoom: f64,
    /// サイドバーで 1 行に収まらないタスク名の表示方法です。
    #[schemars(title = "長いタスク名")]
    pub task_title_overflow: TitleOverflow,
    /// タスクカードの 2 行目に、オンにした項目をこの順に表示します。すべてオフにすると 2 行目を表示しません。
    #[schemars(title = "タスクカードの表示項目", extend("x-ordered" = true))]
    pub task_card_meta: Vec<CardMeta>,
    /// 空にすると組み込みの配色を使います。
    /// `~/.asterism/themes/<名前>.toml` の名前で指定します。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "配色テーマ")]
    pub color_theme: Option<String>,
    /// 配色テーマごとに色を上書きします。
    /// 名前には配色テーマの名前を指定します。例: `[appearance.theme_overrides.solarized.colors]`
    #[schemars(title = "テーマごとの上書き")]
    pub theme_overrides: BTreeMap<String, ThemeOverride>,
    /// エクスプローラーに表示するファイルアイコンです。
    #[schemars(title = "ファイルアイコン")]
    pub file_icons: FileIcons,
    /// CSS 変数を上書きします。配色テーマより優先されます。
    /// テーマごとの上書きよりも優先されます。例: `--a-bg=#101418`
    /// 変数: `--a-bg`・`--a-panel`・`--a-raised`・`--a-fg`・`--a-muted`・`--a-border`・`--a-warn`・`--a-ok`・`--a-err`・`--a-info`
    #[schemars(title = "色の上書き")]
    pub colors: BTreeMap<String, String>,
    /// 追加で読み込む CSS ファイル（.css）のパスです。
    /// 相対パスは Asterism のホームから、`~/` で始めるとホームフォルダから探します。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "ユーザー CSS")]
    pub custom_css: Option<String>,
    /// メニューバーにアイコンを表示します。承認待ちの数とエージェントの一覧を表示し、クリックするとそのタスクを開きます。
    #[schemars(title = "メニューバーのアイコン")]
    pub tray: bool,
    /// ウィンドウの背景を半透明にし、後ろに画像を表示します。
    #[schemars(title = "半透明と背景画像")]
    pub translucency: Translucency,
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
            translucency: Translucency::default(),
        }
    }
}
