//! ターミナルで動くエージェントが起動したサブエージェントの一覧（ターミナルごとに 1 つ。持ち主は `Terminals`）。
//! 読むのは Claude Code のフックの入力（`SubagentStart`・`SubagentStop`・`Agent` / `Task` ツールの `PreToolUse`・`PostToolUse`・`SessionEnd`）。
//! 説明（ツールの `description`）は `SubagentStart` に無く、ツールの呼び出しにしか無いので、呼び出しを保留しておき、始まった順に当てる。
//! `PostToolUse` には呼び出しとサブエージェントの ID が両方あるので、そこで正しい説明に直す。

use serde::Serialize;
use serde_json::Value;

/// 1 つのターミナルで覚えるサブエージェントの数の上限（古いものから捨てる）
const MAX: usize = 50;
/// 保留した呼び出しを捨てるまでの時間（ミリ秒。承認で断られた呼び出しは始まらないため）
const PENDING_MS: u64 = 10 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SubagentStatus {
    Running,
    Done,
    /// 終わりの知らせが来ないまま、親のエージェントが終わった
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subagent {
    /// エージェントが付けた ID（`agent_id`）
    pub id: String,
    /// 種類（`agent_type`。`general-purpose`・`Explore` など）
    pub kind: String,
    /// 任せた仕事の説明（ツールの `description`。分からなければ空）
    pub description: String,
    pub status: SubagentStatus,
    /// 始まった・終わった時刻（UNIX 時刻のミリ秒）
    pub started: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<u64>,
    /// 最後の発言（終わったときの `last_assistant_message`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message: Option<String>,
    /// 発言の記録のファイル（`agent_transcript_path`）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcript: Option<String>,
}

struct Pending {
    tool_use_id: String,
    kind: String,
    description: String,
    at: u64,
}

#[derive(Default)]
pub struct Subagents {
    list: Vec<Subagent>,
    pending: Vec<Pending>,
}

/// サブエージェントを起動するツール（今は `Agent`。古い版は `Task`）
fn spawns(input: &Value) -> bool {
    matches!(input["tool_name"].as_str(), Some("Agent" | "Task"))
}

fn kind_of(tool_input: &Value) -> String {
    // 種類を書かずに呼ぶと general-purpose になる
    tool_input["subagent_type"].as_str().unwrap_or("general-purpose").to_string()
}

fn text(v: &Value) -> Option<String> {
    v.as_str().filter(|s| !s.is_empty()).map(String::from)
}

impl Subagents {
    pub fn list(&self) -> Vec<Subagent> {
        self.list.clone()
    }

    /// フックの入力を読む。一覧が変わったら true（`now` は UNIX 時刻のミリ秒）
    pub fn hook(&mut self, event: &str, input: &Value, now: u64) -> bool {
        match event {
            "PreToolUse" if spawns(input) => {
                self.pending.retain(|p| now.saturating_sub(p.at) < PENDING_MS);
                self.pending.push(Pending {
                    tool_use_id: input["tool_use_id"].as_str().unwrap_or_default().into(),
                    kind: kind_of(&input["tool_input"]),
                    description: input["tool_input"]["description"].as_str().unwrap_or_default().into(),
                    at: now,
                });
                false
            }
            "SubagentStart" => {
                let Some(id) = text(&input["agent_id"]) else { return false };
                let kind = input["agent_type"].as_str().unwrap_or_default().to_string();
                let description = self
                    .pending
                    .iter()
                    .position(|p| p.kind == kind)
                    .map(|i| self.pending.remove(i).description)
                    .unwrap_or_default();
                self.list.retain(|s| s.id != id);
                self.list.push(Subagent {
                    id,
                    kind,
                    description,
                    status: SubagentStatus::Running,
                    started: now,
                    ended: None,
                    last_message: None,
                    transcript: None,
                });
                let over = self.list.len().saturating_sub(MAX);
                self.list.drain(..over);
                true
            }
            "SubagentStop" => {
                let Some(s) = self.find(&input["agent_id"]) else { return false };
                s.status = SubagentStatus::Done;
                s.ended = Some(now);
                s.last_message = text(&input["last_assistant_message"]);
                s.transcript = text(&input["agent_transcript_path"]);
                true
            }
            "PostToolUse" if spawns(input) => {
                let call = input["tool_use_id"].as_str().unwrap_or_default();
                self.pending.retain(|p| p.tool_use_id != call);
                let description = input["tool_input"]["description"].as_str().unwrap_or_default().to_string();
                match self.find(&input["tool_response"]["agentId"]) {
                    Some(s) if s.description != description => {
                        s.description = description;
                        true
                    }
                    _ => false,
                }
            }
            "SessionEnd" => {
                self.pending.clear();
                let mut changed = false;
                for s in self.list.iter_mut().filter(|s| s.status == SubagentStatus::Running) {
                    s.status = SubagentStatus::Failed;
                    s.ended = Some(now);
                    changed = true;
                }
                changed
            }
            _ => false,
        }
    }

    fn find(&mut self, id: &Value) -> Option<&mut Subagent> {
        let id = id.as_str()?;
        self.list.iter_mut().find(|s| s.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(event: &str, call: &str, description: &str) -> Value {
        json!({ "hook_event_name": event, "tool_name": "Agent", "tool_use_id": call,
            "tool_input": { "description": description, "prompt": "...", "subagent_type": "general-purpose" } })
    }

    #[test]
    fn a_subagent_from_call_to_stop() {
        let mut s = Subagents::default();
        assert!(!s.hook("PreToolUse", &call("PreToolUse", "t1", "count files"), 1));
        assert!(!s.hook("PreToolUse", &json!({ "tool_name": "Bash", "tool_input": {} }), 1));
        assert!(s.hook("SubagentStart", &json!({ "agent_id": "a1", "agent_type": "general-purpose" }), 2));
        assert_eq!(s.list()[0].description, "count files");
        assert_eq!(s.list()[0].status, SubagentStatus::Running);
        let stop = json!({ "agent_id": "a1", "agent_type": "general-purpose",
            "agent_transcript_path": "/h/.claude/projects/-w-web-app/s1/subagents/agent-a1.jsonl", "last_assistant_message": "2 files" });
        assert!(s.hook("SubagentStop", &stop, 5));
        let a = &s.list()[0];
        assert_eq!((&a.status, a.ended, a.last_message.as_deref()), (&SubagentStatus::Done, Some(5), Some("2 files")));
        assert!(a.transcript.as_deref().unwrap().ends_with("agent-a1.jsonl"));
        assert!(!s.hook("SubagentStop", &json!({ "agent_id": "zz" }), 6), "知らない ID は無視する");
    }

    #[test]
    fn a_refused_call_is_corrected_when_the_tool_returns() {
        let mut s = Subagents::default();
        // 承認で断られた呼び出しは始まらず、保留だけが残る
        s.hook("PreToolUse", &call("PreToolUse", "t0", "refused"), 1);
        s.hook("PreToolUse", &call("PreToolUse", "t1", "real"), 2);
        s.hook("SubagentStart", &json!({ "agent_id": "a1", "agent_type": "general-purpose" }), 3);
        assert_eq!(s.list()[0].description, "refused", "始まった順に当てるので、残った保留を取り違える");
        let mut post = call("PostToolUse", "t1", "real");
        post["tool_response"] = json!({ "status": "async_launched", "agentId": "a1" });
        assert!(s.hook("PostToolUse", &post, 4));
        assert_eq!(s.list()[0].description, "real");
        // 古い保留は捨てる
        s.hook("PreToolUse", &call("PreToolUse", "t2", "stale"), 5);
        s.hook("PreToolUse", &call("PreToolUse", "t3", "fresh"), 5 + PENDING_MS);
        s.hook("SubagentStart", &json!({ "agent_id": "a2", "agent_type": "general-purpose" }), 6 + PENDING_MS);
        assert_eq!(s.list()[1].description, "fresh");
    }

    #[test]
    fn running_ones_fail_when_the_session_ends_and_the_list_is_capped() {
        let mut s = Subagents::default();
        for i in 0..MAX + 2 {
            s.hook("SubagentStart", &json!({ "agent_id": format!("a{i}"), "agent_type": "Explore" }), i as u64);
        }
        assert_eq!(s.list().len(), MAX);
        assert_eq!(s.list()[0].id, "a2", "古いものから捨てる");
        assert_eq!(s.list()[0].description, "", "呼び出しが分からなければ説明は空");
        assert!(s.hook("SessionEnd", &json!({}), 100));
        assert!(s.list().iter().all(|a| a.status == SubagentStatus::Failed && a.ended == Some(100)));
        assert!(!s.hook("SessionEnd", &json!({}), 101));
    }
}
