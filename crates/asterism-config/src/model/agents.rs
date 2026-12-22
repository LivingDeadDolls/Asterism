use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// ACP エージェントの起動方法と既定値
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct AgentProfile {
    /// 表示名
    pub label: String,
    /// ロゴの表示に使うプロバイダー（anthropic / openai / google など）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// ACP サーバとして起動するコマンド
    pub command: String,
    pub args: Vec<String>,
    /// ターミナルで起動するときのコマンド（エージェントの CLI をそのまま動かす）
    pub terminal_command: String,
    /// 環境変数。値に `keychain:<名前>` と書くとキーチェーンから読む
    pub env: BTreeMap<String, String>,
    /// タスク作成で選べるモデルの候補（ACP の config option `model` に渡す値）
    pub models: Vec<String>,
    /// 既定のモデル。省略するとエージェント側の既定
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
    /// 既定のセッションモード（ACP の mode id）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_mode: Option<String>,
    /// その他の ACP config option の既定値
    pub config_options: BTreeMap<String, String>,
    pub enabled: bool,
    /// このエージェントのタスクでだけ効かせる設定（VS Code の言語別の設定に当たる）。書き方は設定ファイルと同じ。
    /// 例: `[agents.profiles.codex.overrides.approval] mode = "supervised"`。
    /// 各階層の分を、4 つの階層を合成した後に同じ順で重ねる。中の `agents` と `approval.rules` は使えない（ルールは `agent` で絞る）
    pub overrides: BTreeMap<String, serde_json::Value>,
}

impl Default for AgentProfile {
    fn default() -> Self {
        Self {
            label: String::new(),
            provider: None,
            command: String::new(),
            args: vec![],
            terminal_command: String::new(),
            env: BTreeMap::new(),
            models: vec![],
            default_model: None,
            default_mode: None,
            config_options: BTreeMap::new(),
            enabled: true,
            overrides: BTreeMap::new(),
        }
    }
}

/// エージェント
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Agents {
    /// 新しいタスクで使うエージェント（profiles のキー）
    pub default: String,
    /// エージェントの定義。キーがエージェント名
    pub profiles: BTreeMap<String, AgentProfile>,
    /// タスク作成で最初に選ばれているエフォート
    pub default_effort: Effort,
}

/// エフォート（考える量）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    #[default]
    Medium,
    High,
    Xhigh,
    Max,
}

fn profile(label: &str, provider: &str, command: &str, args: &[&str], terminal: &str, models: &[&str]) -> AgentProfile {
    AgentProfile {
        label: label.into(),
        provider: Some(provider.into()),
        command: command.into(),
        args: args.iter().map(|a| a.to_string()).collect(),
        terminal_command: terminal.into(),
        models: models.iter().map(|m| m.to_string()).collect(),
        ..Default::default()
    }
}

impl Default for Agents {
    fn default() -> Self {
        // モデルの候補は例。各エージェントで使えるものに設定で書き換える
        let claude = profile(
            "Claude Code",
            "anthropic",
            "npx",
            &["-y", "@agentclientprotocol/claude-agent-acp"],
            "claude",
            &["claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"],
        );
        let codex = profile(
            "Codex",
            "openai",
            "npx",
            &["-y", "@agentclientprotocol/codex-acp"],
            "codex",
            &["gpt-5-codex", "gpt-5"],
        );
        let gemini =
            profile("Gemini CLI", "google", "gemini", &["--acp"], "gemini", &["gemini-2.5-pro", "gemini-2.5-flash"]);
        Self {
            default: "claude".into(),
            default_effort: Effort::Medium,
            profiles: BTreeMap::from([("claude".into(), claude), ("codex".into(), codex), ("gemini".into(), gemini)]),
        }
    }
}
