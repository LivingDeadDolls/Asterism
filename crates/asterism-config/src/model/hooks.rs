use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::notifications::AgentEvent;

/// エージェントのイベントで実行する処理です。「コマンド」と「Webhook」のどちらか、または両方を指定します。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    #[schemars(title = "イベント")]
    pub event: AgentEvent,
    /// 対象のエージェントです（* が使えます）。
    #[serde(default = "any")]
    #[schemars(title = "エージェント")]
    pub agent: String,
    /// 対象のプロジェクトのフォルダ名です（* が使えます）。
    #[serde(default = "any")]
    #[schemars(title = "プロジェクト")]
    pub repo: String,
    /// ワークツリーで実行するシェルコマンドです。イベントは環境変数 ASTERISM_EVENT で渡します。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "コマンド")]
    pub run: Option<String>,
    /// イベントを JSON で POST する URL です。`keychain:<名前>` と書くと、送信時にキーチェーンから読み込みます。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Webhook")]
    pub webhook: Option<String>,
    /// コマンドと Webhook のタイムアウトの秒数です。
    #[serde(default = "timeout")]
    #[schemars(title = "タイムアウト")]
    pub timeout_secs: u32,
}

fn any() -> String {
    "*".into()
}

fn timeout() -> u32 {
    30
}

/// フック
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Hooks {
    /// 承認待ち・応答の完了・エラーのときに、コマンドを実行するか Webhook を送ります。
    #[schemars(title = "フック")]
    pub on: Vec<Hook>,
}

impl Hooks {
    /// 起きたイベントに当たるフック（上から順に、当たるものすべて）。run も webhook も無いものは除く。
    /// `glob(パターン, 名前)` はエージェント名・リポジトリ名の glob の判定（呼ぶ側が asterism-approval の `text_matches` を渡す。
    /// 責務の crate どうしの依存を作らないため）
    pub fn matching(
        &self,
        event: AgentEvent,
        agent: &str,
        repo: &str,
        glob: &dyn Fn(&str, &str) -> bool,
    ) -> Vec<&Hook> {
        self.on
            .iter()
            .filter(|h| h.run.is_some() || h.webhook.is_some())
            .filter(|h| h.event.covers(event) && glob(&h.agent, agent) && glob(&h.repo, repo))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テスト用の glob（`*` と、末尾の `*` だけ）
    fn glob(p: &str, t: &str) -> bool {
        p == "*" || p == t || p.strip_suffix('*').is_some_and(|pre| t.starts_with(pre))
    }

    fn hook(event: AgentEvent, agent: &str, repo: &str) -> Hook {
        Hook {
            event,
            agent: agent.into(),
            repo: repo.into(),
            run: Some("true".into()),
            webhook: None,
            timeout_secs: 30,
        }
    }

    #[test]
    fn hooks_match_by_event_agent_and_repo_globs() {
        let hooks = Hooks {
            on: vec![
                hook(AgentEvent::TurnFinished, "*", "*"),
                hook(AgentEvent::Any, "codex", "web-*"),
                hook(AgentEvent::Error, "*", "*"),
                Hook { run: None, ..hook(AgentEvent::Any, "*", "*") },
            ],
        };
        assert_eq!(hooks.matching(AgentEvent::TurnFinished, "claude", "web-app", &glob).len(), 1);
        assert_eq!(hooks.matching(AgentEvent::TurnFinished, "codex", "web-app", &glob).len(), 2);
        assert_eq!(
            hooks.matching(AgentEvent::ApprovalRequested, "codex", "cli", &glob).len(),
            0,
            "リポジトリの glob に当たらない"
        );
        assert_eq!(hooks.matching(AgentEvent::Error, "claude", "x", &glob).len(), 1);
    }
}
