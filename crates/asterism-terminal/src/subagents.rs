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
/// 最後の発言として覚える長さ（文字。terminal.list の行ごとに載るため。全文は記録で読む）
const LAST_MESSAGE_MAX: usize = 2000;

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
    /// 裏で動かす呼び出し（`run_in_background`）。親のターンが終わっても動き続ける
    #[serde(skip)]
    pub background: bool,
}

struct Pending {
    tool_use_id: String,
    kind: String,
    description: String,
    background: bool,
    at: u64,
}

#[derive(Default)]
pub struct Subagents {
    list: Vec<Subagent>,
    pending: Vec<Pending>,
    /// 一覧の持ち主のセッション（フックの `session_id`）
    session: Option<String>,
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

    /// 動作中のものがある（親が入力待ちでも、子が作業している）
    pub fn running(&self) -> bool {
        self.list.iter().any(|s| s.status == SubagentStatus::Running)
    }

    /// フックの入力を読む。一覧が変わったら true（`now` は UNIX 時刻のミリ秒）
    pub fn hook(&mut self, event: &str, input: &Value, now: u64) -> bool {
        // 同じターミナルで起動し直した・/clear した: 前のセッションのものは出さない
        let mut cleared = false;
        if let Some(session) = text(&input["session_id"])
            && self.session.replace(session.clone()).is_some_and(|s| s != session)
        {
            cleared = !self.list.is_empty();
            self.list.clear();
            self.pending.clear();
        }
        self.apply(event, input, now) || cleared
    }

    fn apply(&mut self, event: &str, input: &Value, now: u64) -> bool {
        match event {
            "PreToolUse" if spawns(input) => {
                self.pending.retain(|p| now.saturating_sub(p.at) < PENDING_MS);
                self.pending.push(Pending {
                    tool_use_id: input["tool_use_id"].as_str().unwrap_or_default().into(),
                    kind: kind_of(&input["tool_input"]),
                    description: input["tool_input"]["description"].as_str().unwrap_or_default().into(),
                    background: input["tool_input"]["run_in_background"] == true,
                    at: now,
                });
                false
            }
            "SubagentStart" => {
                let Some(id) = text(&input["agent_id"]) else { return false };
                let kind = input["agent_type"].as_str().unwrap_or_default().to_string();
                let (description, background) = self
                    .pending
                    .iter()
                    .position(|p| p.kind == kind)
                    .map(|i| self.pending.remove(i))
                    .map(|p| (p.description, p.background))
                    // 呼び出しが分からないもの（Workflow の子など）は、親のターンの終わりで止まったとはみなさない
                    .unwrap_or((String::new(), true));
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
                    background,
                });
                let over = self.list.len().saturating_sub(MAX);
                self.list.drain(..over);
                true
            }
            "SubagentStop" => {
                let Some(s) = self.find(&input["agent_id"]) else { return false };
                s.status = SubagentStatus::Done;
                s.ended = Some(now);
                s.last_message =
                    text(&input["last_assistant_message"]).map(|m| m.chars().take(LAST_MESSAGE_MAX).collect());
                s.transcript = text(&input["agent_transcript_path"]);
                true
            }
            "PostToolUse" if spawns(input) => {
                let call = input["tool_use_id"].as_str().unwrap_or_default();
                self.pending.retain(|p| p.tool_use_id != call);
                let description = input["tool_input"]["description"].as_str().unwrap_or_default().to_string();
                // run_in_background を省いても裏で動くことがある（起動した直後に async_launched で返る）
                let launched = input["tool_response"]["status"] == "async_launched";
                match self.find(&input["tool_response"]["agentId"]) {
                    Some(s) => {
                        s.background |= launched;
                        let changed = s.description != description;
                        s.description = description;
                        changed
                    }
                    None => false,
                }
            }
            "SessionEnd" => {
                self.pending.clear();
                self.fail_running(now, |_| true)
            }
            // 親のターンが終わった・次の指示が来た: 裏で動かすもの以外は終わっている（Esc で止めると SubagentStop が来ない）
            "Stop" | "UserPromptSubmit" => self.fail_running(now, |s| !s.background),
            _ => false,
        }
    }

    /// 動作中のまま終わりの知らせが来なかったものを「止まった」にする
    fn fail_running(&mut self, now: u64, which: impl Fn(&Subagent) -> bool) -> bool {
        let mut changed = false;
        for s in self.list.iter_mut().filter(|s| s.status == SubagentStatus::Running && which(s)) {
            s.status = SubagentStatus::Failed;
            s.ended = Some(now);
            changed = true;
        }
        changed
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
    fn an_interrupted_subagent_stops_with_the_turn_but_a_background_one_keeps_running() {
        let mut s = Subagents::default();
        let mut bg = call("PreToolUse", "t1", "watch");
        bg["tool_input"]["run_in_background"] = json!(true);
        s.hook("PreToolUse", &bg, 1);
        s.hook("SubagentStart", &json!({ "agent_id": "bg", "agent_type": "general-purpose" }), 2);
        s.hook("PreToolUse", &call("PreToolUse", "t2", "fix"), 3);
        s.hook("SubagentStart", &json!({ "agent_id": "fg", "agent_type": "general-purpose" }), 4);
        // run_in_background を省いても、起動した直後の async_launched で裏と分かる
        s.hook("PreToolUse", &call("PreToolUse", "t3", "async"), 3);
        s.hook("SubagentStart", &json!({ "agent_id": "as", "agent_type": "general-purpose" }), 4);
        let post = json!({ "tool_name": "Agent", "tool_use_id": "t3", "tool_input": { "description": "async" },
            "tool_response": { "status": "async_launched", "agentId": "as" } });
        s.hook("PostToolUse", &post, 4);
        // 呼び出しの分からないもの（Workflow の子）
        s.hook("SubagentStart", &json!({ "agent_id": "wf", "agent_type": "general-purpose" }), 4);
        assert!(s.hook("UserPromptSubmit", &json!({}), 5), "Esc で止めた後の次の指示");
        let status = |id: &str| s.list().into_iter().find(|a| a.id == id).unwrap().status;
        assert_eq!(
            (status("bg"), status("fg"), status("as"), status("wf")),
            (SubagentStatus::Running, SubagentStatus::Failed, SubagentStatus::Running, SubagentStatus::Running)
        );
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

    #[test]
    fn a_new_session_starts_an_empty_list_and_long_messages_are_cut() {
        let mut s = Subagents::default();
        s.hook("SubagentStart", &json!({ "session_id": "s1", "agent_id": "a1", "agent_type": "x" }), 1);
        let stop = json!({ "session_id": "s1", "agent_id": "a1", "last_assistant_message": "あ".repeat(LAST_MESSAGE_MAX + 5) });
        s.hook("SubagentStop", &stop, 2);
        assert_eq!(s.list()[0].last_message.as_ref().unwrap().chars().count(), LAST_MESSAGE_MAX);
        assert!(!s.hook("Stop", &json!({ "session_id": "s1" }), 3), "同じセッションなら残す");
        assert!(s.hook("UserPromptSubmit", &json!({ "session_id": "s2" }), 4), "別のセッションになったら空にする");
        assert!(s.list().is_empty());
    }
}
