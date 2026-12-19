use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AgentEvent {
    /// 承認待ちになったとき
    ApprovalRequested,
    /// 応答が完了したとき
    TurnFinished,
    /// エラー
    Error,
    /// すべて
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// システム通知
    System,
    /// サウンド
    Sound,
    /// バッジ
    Badge,
}

/// 条件付きの通知のルールです。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NotifyRule {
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
    #[schemars(title = "通知方法")]
    pub channels: Vec<Channel>,
    /// 鳴らすサウンドです（ファイルパスか macOS のサウンド名）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "サウンド")]
    pub sound: Option<String>,
}

fn any() -> String {
    "*".into()
}

/// 通知
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Notifications {
    #[schemars(title = "通知する")]
    pub enabled: bool,
    /// アプリが前面にあるときは、システム通知を表示しません。
    #[schemars(title = "前面のときは通知しない")]
    pub mute_when_focused: bool,
    /// 上から順に照合し、一致したルールをすべて適用します。
    #[schemars(title = "通知のルール")]
    pub rules: Vec<NotifyRule>,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            enabled: true,
            mute_when_focused: true,
            rules: vec![NotifyRule {
                event: AgentEvent::ApprovalRequested,
                agent: any(),
                repo: any(),
                channels: vec![Channel::System, Channel::Badge],
                sound: None,
            }],
        }
    }
}

impl AgentEvent {
    /// 設定に書いたイベント（`any` はどれにも当たる）が、起きたイベントに当たるか
    pub fn covers(self, happened: AgentEvent) -> bool {
        self == AgentEvent::Any || self == happened
    }
}

impl Notifications {
    /// 起きたイベントに当たる規則（上から順に、当たるものすべて）。通知を切っていれば無し。`glob` は `Hooks::matching` と同じ
    pub fn matching(
        &self,
        event: AgentEvent,
        agent: &str,
        repo: &str,
        glob: &dyn Fn(&str, &str) -> bool,
    ) -> Vec<&NotifyRule> {
        if !self.enabled {
            return vec![];
        }
        self.rules.iter().filter(|r| r.event.covers(event) && glob(&r.agent, agent) && glob(&r.repo, repo)).collect()
    }
}

/// 1 つのイベントで出す通知（重ならないように 1 つずつ）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    /// OS の通知
    System,
    /// 音（ファイルパスか macOS のサウンド名。規則に書いていなければ既定の音）
    Sound(Option<String>),
    /// Dock のバッジ（承認待ちの数）
    Badge,
}

impl Notifications {
    /// 起きたイベントで出す通知。当たった規則の通知先を合わせ、`mute_when_focused` でアプリが前面なら OS の通知を出さない
    pub fn deliveries(
        &self,
        event: AgentEvent,
        agent: &str,
        repo: &str,
        focused: bool,
        glob: &dyn Fn(&str, &str) -> bool,
    ) -> Vec<Delivery> {
        let mut out: Vec<Delivery> = vec![];
        for rule in self.matching(event, agent, repo, glob) {
            for ch in &rule.channels {
                let d = match ch {
                    Channel::System if focused && self.mute_when_focused => continue,
                    Channel::System => Delivery::System,
                    Channel::Sound => Delivery::Sound(rule.sound.clone()),
                    Channel::Badge => Delivery::Badge,
                };
                // 音は 1 つだけ鳴らす（最初に当たった規則のもの）
                let dup =
                    out.iter().any(|o| o == &d || (matches!(o, Delivery::Sound(_)) && matches!(d, Delivery::Sound(_))));
                if !dup {
                    out.push(d);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テスト用の glob（`*` と、末尾の `*` だけ）
    fn glob(p: &str, t: &str) -> bool {
        p == "*" || p == t || p.strip_suffix('*').is_some_and(|pre| t.starts_with(pre))
    }

    fn rule(event: AgentEvent, repo: &str, channels: Vec<Channel>, sound: Option<&str>) -> NotifyRule {
        NotifyRule { event, agent: any(), repo: repo.into(), channels, sound: sound.map(String::from) }
    }

    #[test]
    fn deliveries_merge_rules_and_mute_the_system_one_when_focused() {
        let n = Notifications {
            enabled: true,
            mute_when_focused: true,
            rules: vec![
                rule(AgentEvent::ApprovalRequested, "*", vec![Channel::System, Channel::Badge], None),
                rule(AgentEvent::Any, "web-*", vec![Channel::Sound, Channel::System], Some("Glass")),
                rule(AgentEvent::Any, "*", vec![Channel::Sound], Some("Ping")),
            ],
        };
        let d = n.deliveries(AgentEvent::ApprovalRequested, "claude", "web-app", false, &glob);
        assert_eq!(d, [Delivery::System, Delivery::Badge, Delivery::Sound(Some("Glass".into()))]);
        let d = n.deliveries(AgentEvent::ApprovalRequested, "claude", "web-app", true, &glob);
        assert_eq!(d, [Delivery::Badge, Delivery::Sound(Some("Glass".into()))], "前面なら OS の通知は出さない");
        assert_eq!(
            n.deliveries(AgentEvent::TurnFinished, "claude", "cli", false, &glob),
            [Delivery::Sound(Some("Ping".into()))]
        );
        let off = Notifications { enabled: false, ..n };
        assert!(off.deliveries(AgentEvent::Any, "a", "b", false, &glob).is_empty());
    }
}
