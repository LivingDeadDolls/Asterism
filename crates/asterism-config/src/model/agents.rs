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
    /// 環境変数。値に `keychain:<名前>` と書くとキーチェーンから読む
    pub env: BTreeMap<String, String>,
    /// 既定のモデル（ACP の config option `model`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
    /// 既定のセッションモード（ACP の mode id）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_mode: Option<String>,
    /// その他の ACP config option の既定値
    pub config_options: BTreeMap<String, String>,
    pub enabled: bool,
}

impl Default for AgentProfile {
    fn default() -> Self {
        Self {
            label: String::new(),
            provider: None,
            command: String::new(),
            args: vec![],
            env: BTreeMap::new(),
            default_model: None,
            default_mode: None,
            config_options: BTreeMap::new(),
            enabled: true,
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
}

fn npx(label: &str, provider: &str, package: &str) -> AgentProfile {
    AgentProfile {
        label: label.into(),
        provider: Some(provider.into()),
        command: "npx".into(),
        args: vec!["-y".into(), package.into()],
        ..Default::default()
    }
}

impl Default for Agents {
    fn default() -> Self {
        let gemini = AgentProfile {
            label: "Gemini CLI".into(),
            provider: Some("google".into()),
            command: "gemini".into(),
            args: vec!["--acp".into()],
            ..Default::default()
        };
        Self {
            default: "claude".into(),
            profiles: BTreeMap::from([
                ("claude".into(), npx("Claude Code", "anthropic", "@agentclientprotocol/claude-agent-acp")),
                ("codex".into(), npx("Codex", "openai", "@agentclientprotocol/codex-acp")),
                ("gemini".into(), gemini),
            ]),
        }
    }
}
