use asterism_approval::matcher::text_matches;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AgentEvent {
    ApprovalRequested,
    TurnFinished,
    Error,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    System,
    Sound,
    Badge,
}

/// 条件つきの通知先
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NotifyRule {
    pub event: AgentEvent,
    /// エージェント名の glob
    #[serde(default = "any")]
    pub agent: String,
    /// リポジトリ名の glob
    #[serde(default = "any")]
    pub repo: String,
    pub channels: Vec<Channel>,
    /// 鳴らす音（ファイルパスか macOS のサウンド名）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
}

fn any() -> String {
    "*".into()
}

/// 通知
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Notifications {
    pub enabled: bool,
    /// アプリが前面にあるときは system 通知を出さない
    pub mute_when_focused: bool,
    /// 上から順に評価し、一致したものをすべて適用する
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
    /// 起きたイベントに当たる規則（上から順に、当たるものすべて）。通知を切っていれば無し
    pub fn matching(&self, event: AgentEvent, agent: &str, repo: &str) -> Vec<&NotifyRule> {
        if !self.enabled {
            return vec![];
        }
        self.rules
            .iter()
            .filter(|r| r.event.covers(event) && text_matches(&r.agent, agent) && text_matches(&r.repo, repo))
            .collect()
    }
}
