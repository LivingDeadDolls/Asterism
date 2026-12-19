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
    /// プレビュー（ローカルの開発サーバーのページ）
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

/// タスクを開いたときのレイアウトです。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LayoutPreset {
    #[schemars(title = "メインのタブ", extend("x-ordered" = true))]
    pub main: Vec<PanelKind>,
    /// 分割先に開くタブです。すべてオフにすると分割しません。
    #[schemars(title = "分割先のタブ", extend("x-ordered" = true))]
    pub side: Vec<PanelKind>,
    #[schemars(title = "分割の向き")]
    pub direction: SplitDirection,
    /// 分割先の大きさを、全体に対する割合（0〜1）で指定します。
    #[schemars(title = "分割先の大きさ")]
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

/// タスクの一覧を表示するサイドバーです。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Sidebar {
    /// 既定の幅です。境界をドラッグすると 180〜480 の範囲で変更でき、ダブルクリックするとこの幅に戻ります。
    #[schemars(range(min = 180, max = 480))]
    #[schemars(title = "幅", extend("x-unit" = "px"))]
    pub width: u16,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self { width: 260 }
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
    /// セッション（ターミナルで動かしたエージェントの過去のセッション。再開・分岐できます）
    Sessions,
    /// 検索（ファイルの中身の全文検索）
    Search,
    /// ポート（ターミナルで起動したサーバーが待ち受けているポート。クリックするとブラウザで開きます）
    Ports,
}

/// 右パネル
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct RightPanel {
    /// 上部に、オンにしたビューをこの順に並べます。オフにしたビューは表示しません。
    #[schemars(title = "ビュー", extend("x-ordered" = true))]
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
    /// タスクを最初に開いたときに開くタブです。既定は Terminal 1 つです。
    /// 空にしても、タブが 1 つも無ければ Terminal を 1 つ開きます。例: `main = ["chat"]`、`side = ["diff", "terminal"]`
    #[schemars(title = "最初に開くタブ")]
    pub default: LayoutPreset,
    /// コマンド「レイアウトを適用」で切り替えます。
    /// コマンド ID は `layout.apply`、引数は `{ name = "<名前>" }` です。
    #[schemars(title = "保存したレイアウト")]
    pub presets: BTreeMap<String, LayoutPreset>,
    /// タスクごとに最後のレイアウトを記憶し、次に開いたときに元に戻します。
    #[schemars(title = "タスクごとにレイアウトを記憶")]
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
