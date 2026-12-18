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
    pub appearance: appearance::Appearance,
    pub keybindings: keybindings::Keybindings,
    pub layout: layout::Layout,
    pub project: project::Project,
    pub agents: agents::Agents,
    pub mcp: mcp::Mcp,
    pub approval: approval::Approval,
    pub worktree: worktree::Worktree,
    pub notifications: notifications::Notifications,
    pub terminal: terminal::Terminal,
    pub diff: diff::Diff,
    pub editor: editor::Editor,
    pub scm: scm::Scm,
    pub hooks: hooks::Hooks,
    pub timeline: timeline::Timeline,
    pub schedules: schedules::Schedules,
}
