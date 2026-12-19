use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// ACP エージェントの起動方法と既定値です。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct AgentProfile {
    /// 表示名
    #[schemars(title = "表示名")]
    pub label: String,
    /// ロゴの表示に使うプロバイダーです（anthropic / openai / google など）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "プロバイダー")]
    pub provider: Option<String>,
    /// チャットで使う ACP サーバーとして起動するコマンドです。
    #[schemars(title = "チャットの起動コマンド")]
    pub command: String,
    #[schemars(title = "チャットの起動コマンドの引数")]
    pub args: Vec<String>,
    /// ターミナルで起動するときのコマンドです（エージェントの CLI をそのまま実行します）。
    #[schemars(title = "ターミナルの起動コマンド")]
    pub terminal_command: String,
    /// 値に `keychain:<名前>` と書くと、キーチェーンから読み込みます。
    #[schemars(title = "環境変数")]
    pub env: BTreeMap<String, String>,
    /// 新しいタスクで選択できるモデルの候補です。
    /// ACP の config option `model` に渡します。
    #[schemars(title = "選択できるモデル")]
    pub models: Vec<String>,
    /// 空にするとエージェント側の既定を使います。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "既定のモデル")]
    pub default_model: Option<String>,
    /// 既定のセッションモードです。
    /// ACP の mode id で指定します。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "既定のモード")]
    pub default_mode: Option<String>,
    /// エージェントに渡すその他の設定です。
    /// ACP の config option の名前と既定値を指定します。
    #[schemars(title = "その他の既定値")]
    pub config_options: BTreeMap<String, String>,
    #[schemars(title = "有効")]
    pub enabled: bool,
    /// このエージェントのタスクにだけ適用する設定です。
    /// VS Code の言語別の設定に相当し、書き方は設定ファイルと同じです。例: `[agents.profiles.codex.overrides.approval] mode = "supervised"`。
    /// 4 つの階層を合成した後に、各階層の分を同じ順で重ねます。中の `agents` と `approval.rules` は使えません（ルールは `agent` で絞り込みます）。
    #[schemars(title = "このエージェントだけの設定")]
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
    /// 新しいタスクで使うエージェントです。
    #[schemars(title = "既定のエージェント", extend("x-project" = true))]
    pub default: String,
    /// エージェントごとの起動方法です。
    /// 名前がエージェント名になります。
    #[schemars(title = "エージェントの定義")]
    pub profiles: BTreeMap<String, AgentProfile>,
    /// 新しいタスクで最初に選択されているエフォートです。
    #[schemars(title = "既定のエフォート")]
    pub default_effort: Effort,
}

/// エフォート（考える量）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    /// 低い
    Low,
    /// 標準
    #[default]
    Medium,
    /// 高い
    High,
    /// 非常に高い
    Xhigh,
    /// 最大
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
