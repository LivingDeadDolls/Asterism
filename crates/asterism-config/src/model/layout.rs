use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PanelKind {
    Chat,
    Diff,
    Terminal,
    Board,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SplitDirection {
    #[default]
    Right,
    Below,
}

/// タスクを開いたときの初期レイアウト
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LayoutPreset {
    /// 主グループのタブ
    pub main: Vec<PanelKind>,
    /// 分割した側のタブ（空なら分割しない）
    pub side: Vec<PanelKind>,
    /// 分割する向き
    pub direction: SplitDirection,
    /// 分割した側の大きさ（全体に対する割合）
    pub side_ratio: f32,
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

/// レイアウト
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Layout {
    /// 新しいタスクの初期レイアウト
    pub default: LayoutPreset,
    /// 名前付きのレイアウト。コマンド `layout.apply.<名前>` で適用する
    pub presets: BTreeMap<String, LayoutPreset>,
    /// タスクごとに最後のレイアウトを覚える
    pub remember_per_task: bool,
}

impl Default for Layout {
    fn default() -> Self {
        let focus = LayoutPreset { main: vec![PanelKind::Chat], side: vec![], ..LayoutPreset::default() };
        let monitor = LayoutPreset {
            main: vec![PanelKind::Board],
            side: vec![PanelKind::Chat],
            direction: SplitDirection::Right,
            side_ratio: 0.45,
        };
        Self {
            default: LayoutPreset::default(),
            presets: BTreeMap::from([("focus".into(), focus), ("monitor".into(), monitor)]),
            remember_per_task: true,
        }
    }
}
