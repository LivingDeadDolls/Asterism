use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// エージェントとのセッションを開始するときに、エージェントへ渡す MCP サーバーです。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Mcp {
    /// サーバーの名前ごとの起動方法です。例: `[mcp.servers.playwright] command = "npx"`
    #[schemars(title = "MCP サーバー", extend("x-project" = true))]
    pub servers: BTreeMap<String, McpServer>,
}

/// stdio で動く MCP サーバーです。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct McpServer {
    /// 起動するコマンドです。
    #[schemars(title = "コマンド")]
    pub command: String,
    #[schemars(title = "引数")]
    pub args: Vec<String>,
    /// 値に `keychain:<名前>` と書くと、サーバーの起動時にキーチェーン（サービス asterism・アカウント <名前>）から読み込みます。キーチェーンへの保存は `asterism secret set <名前>` で行います。
    #[schemars(title = "環境変数")]
    pub env: BTreeMap<String, String>,
    /// 渡す先のエージェント（`agents.profiles` のキー）です。空にするとすべてのエージェントに渡します。
    #[schemars(title = "対象のエージェント")]
    pub agents: Vec<String>,
    /// オフにすると、どのエージェントにも渡しません。
    #[schemars(title = "有効")]
    pub enabled: bool,
}

impl Default for McpServer {
    fn default() -> Self {
        Self { command: String::new(), args: vec![], env: BTreeMap::new(), agents: vec![], enabled: true }
    }
}

impl Mcp {
    /// そのエージェントに渡すサーバー（名前の順）。コマンドが空のものは渡さない
    pub fn for_agent(&self, agent: &str) -> Vec<(&str, &McpServer)> {
        self.servers
            .iter()
            .filter(|(_, s)| {
                s.enabled && !s.command.is_empty() && (s.agents.is_empty() || s.agents.iter().any(|a| a == agent))
            })
            .map(|(n, s)| (n.as_str(), s))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servers_go_to_every_agent_unless_limited_or_disabled() {
        let s = |agents: &[&str], enabled: bool| McpServer {
            command: "npx".into(),
            agents: agents.iter().map(|a| a.to_string()).collect(),
            enabled,
            ..Default::default()
        };
        let mcp = Mcp {
            servers: BTreeMap::from([
                ("all".into(), s(&[], true)),
                ("codex-only".into(), s(&["codex"], true)),
                ("off".into(), s(&[], false)),
                ("no-command".into(), McpServer::default()),
            ]),
        };
        let names = |a: &str| mcp.for_agent(a).into_iter().map(|(n, _)| n.to_string()).collect::<Vec<_>>();
        assert_eq!(names("claude"), ["all"]);
        assert_eq!(names("codex"), ["all", "codex-only"]);
    }
}
