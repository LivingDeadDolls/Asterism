//! 設定の型。カテゴリごとに 1 ファイル。

pub mod agents;
pub mod appearance;
pub mod approval;
pub mod diff;
pub mod editor;
pub mod hooks;
pub mod keybindings;
pub mod layout;
pub mod mcp;
pub mod menu;
pub mod notifications;
pub mod project;
pub mod schedules;
pub mod scm;
pub mod terminal;
pub mod timeline;
pub mod worktree;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Asterism の設定（`~/.asterism/config.toml`、`<repo>/.asterism.toml`、タスク単位の上書き）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    #[schemars(title = "外観")]
    pub appearance: appearance::Appearance,
    #[schemars(title = "キー割り当て")]
    pub keybindings: keybindings::Keybindings,
    #[schemars(title = "レイアウト")]
    pub layout: layout::Layout,
    #[schemars(title = "プロジェクト")]
    pub project: project::Project,
    #[schemars(title = "エージェント")]
    pub agents: agents::Agents,
    #[schemars(title = "MCP")]
    pub mcp: mcp::Mcp,
    #[schemars(title = "承認")]
    pub approval: approval::Approval,
    #[schemars(title = "ワークツリー")]
    pub worktree: worktree::Worktree,
    #[schemars(title = "通知")]
    pub notifications: notifications::Notifications,
    #[schemars(title = "ターミナル")]
    pub terminal: terminal::Terminal,
    #[schemars(title = "Diff")]
    pub diff: diff::Diff,
    #[schemars(title = "エディタ")]
    pub editor: editor::Editor,
    #[schemars(title = "ソース管理")]
    pub scm: scm::Scm,
    #[schemars(title = "フック")]
    pub hooks: hooks::Hooks,
    #[schemars(title = "タイムライン")]
    pub timeline: timeline::Timeline,
    #[schemars(title = "定期実行")]
    pub schedules: schedules::Schedules,
}
