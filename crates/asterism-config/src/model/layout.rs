use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::menu::Menus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PanelKind {
    /// チャット
    Chat,
    /// Diff
    Diff,
    /// ターミナル
    Terminal,
    /// 手元の開発サーバーのページ（子 WebView）
    Preview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SplitDirection {
    /// 右
    #[default]
    Right,
    /// 下
    Below,
}

/// タスクを開いたときの初期レイアウト
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LayoutPreset {
    /// 主グループのタブ
    #[schemars(title = "主グループのタブ")]
    pub main: Vec<PanelKind>,
    /// 分割した側のタブ（空なら分割しない）
    #[schemars(title = "分割した側のタブ")]
    pub side: Vec<PanelKind>,
    /// 分割する向き
    #[schemars(title = "分割の向き")]
    pub direction: SplitDirection,
    /// 分割した側の大きさ（全体に対する割合）
    #[schemars(title = "分割した側の大きさ")]
    pub side_ratio: f64,
}

impl Default for LayoutPreset {
    fn default() -> Self {
        Self {
            main: vec![PanelKind::Chat],
            side: vec![PanelKind::Diff, PanelKind::Terminal],
            direction: SplitDirection::Right,
            side_ratio: 0.4,
        }
    }
}

/// サイドバー（タスクの一覧）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Sidebar {
    /// 幅の既定（px）。境目をつかんで 180〜480 の間で変えられ、ダブルクリックでこの幅に戻る
    #[schemars(range(min = 180, max = 480))]
    #[schemars(title = "幅")]
    pub width: u16,
    /// プロジェクトの「対応済み」の区画を初めは閉じておく
    #[schemars(title = "対応済みを閉じておく")]
    pub done_collapsed: bool,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self { width: 260, done_collapsed: true }
    }
}

/// 右パネルのビュー
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RightView {
    /// エクスプローラー
    Explorer,
    /// ソース管理
    Scm,
    /// サイドチャット
    Sidechat,
    /// サブエージェント
    Subagents,
    /// ターミナルで動かしたエージェントの過去のセッション（再開・分岐）
    Sessions,
    /// ファイルの中身の検索（全文検索）
    Search,
    /// ターミナルで起動したサーバーが待ち受けているポート（押すとブラウザで開く）
    Ports,
}

/// 右パネル
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct RightPanel {
    /// 上に並べるビューと、その順。書かなかったビューは出さない
    #[schemars(title = "ビュー")]
    pub views: Vec<RightView>,
}

impl Default for RightPanel {
    fn default() -> Self {
        Self {
            views: vec![
                RightView::Explorer,
                RightView::Scm,
                RightView::Search,
                RightView::Sessions,
                RightView::Ports,
                RightView::Sidechat,
                RightView::Subagents,
            ],
        }
    }
}

/// レイアウト
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Layout {
    /// タスクを初めて開いたときに開くタブ（起動時に開くタブ）。既定は Terminal を 1 つ。
    /// 空にしても、開いたときにタブが 1 つも無ければ Terminal を 1 つ開く。
    /// 例: `main = ["chat"]`、`side = ["diff", "terminal"]`
    #[schemars(title = "最初に開くタブ")]
    pub default: LayoutPreset,
    /// 名前付きのレイアウト。コマンド `layout.apply`（引数 `{ name = "<名前>" }`）で適用する
    #[schemars(title = "名前付きのレイアウト")]
    pub presets: BTreeMap<String, LayoutPreset>,
    /// タスクごとに最後のレイアウトを覚える
    #[schemars(title = "タスクごとにレイアウトを覚える")]
    pub remember_per_task: bool,
    #[schemars(title = "サイドバー")]
    pub sidebar: Sidebar,
    #[schemars(title = "右パネル")]
    pub right_panel: RightPanel,
    #[schemars(title = "メニュー")]
    pub menus: Menus,
}

impl Default for Layout {
    fn default() -> Self {
        let focus = LayoutPreset { main: vec![PanelKind::Chat], side: vec![], ..LayoutPreset::default() };
        let terminal = LayoutPreset {
            main: vec![PanelKind::Chat],
            side: vec![PanelKind::Terminal],
            direction: SplitDirection::Below,
            side_ratio: 0.4,
        };
        Self {
            default: LayoutPreset { main: vec![PanelKind::Terminal], side: vec![], ..LayoutPreset::default() },
            presets: BTreeMap::from([("focus".into(), focus), ("terminal".into(), terminal)]),
            remember_per_task: true,
            sidebar: Sidebar::default(),
            right_panel: RightPanel::default(),
            menus: Menus::default(),
        }
    }
}
