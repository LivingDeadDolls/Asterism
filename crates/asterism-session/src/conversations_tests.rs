//! 偽のエージェントで、会話の持ち主の決まり（記録・権限の判定と答え・session/load・止める）を確かめる。

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::{
    agent::{AgentEvent, AgentHandle, AgentRuntime, AgentSink, AgentSpec, PermissionAsk, PermissionChoice},
    agent_commands,
    conversations::ConvMessage,
    conversations::{Conversations, Verdict},
    log::{MemorySessionLog, SessionLog},
};

#[derive(Default)]
struct FakeRuntime {
    envs: Mutex<Vec<Vec<(String, String)>>>,
    sinks: Mutex<Vec<AgentSink>>,
    loads: Mutex<Vec<Option<String>>>,
    prompts: Arc<Mutex<Vec<String>>>,
    stopped: Arc<Mutex<u32>>,
}

struct FakeHandle {
    prompts: Arc<Mutex<Vec<String>>>,
    stopped: Arc<Mutex<u32>>,
}

impl AgentHandle for FakeHandle {
    fn prompt(&self, text: &str) -> Result<(), String> {
        self.prompts.lock().unwrap().push(text.into());
        Ok(())
    }
    fn cancel(&self) {}
    fn stop(&mut self) {
        *self.stopped.lock().unwrap() += 1;
    }
}

impl AgentRuntime for FakeRuntime {
    fn start(&self, spec: &AgentSpec, load: Option<&str>, sink: AgentSink) -> Result<Box<dyn AgentHandle>, String> {
        self.envs.lock().unwrap().push(spec.env.clone());
        self.sinks.lock().unwrap().push(sink);
        self.loads.lock().unwrap().push(load.map(String::from));
        Ok(Box::new(FakeHandle { prompts: self.prompts.clone(), stopped: self.stopped.clone() }))
    }
}

fn spec() -> AgentSpec {
    AgentSpec {
        program: "fake".into(),
        args: vec![],
        env: vec![],
        cwd: "/w".into(),
        mcp_servers: vec![],
        model: None,
        effort: None,
    }
}

fn ask(command: &str) -> PermissionAsk {
    PermissionAsk {
        title: Some(format!("{command} を実行")),
        kind: Some("execute".into()),
        raw_input: Some(json!({ "command": command })),
        paths: vec![],
        options: vec![
            PermissionChoice { id: "ok".into(), name: "許可".into(), kind: "allow_once".into() },
            PermissionChoice { id: "no".into(), name: "拒否".into(), kind: "reject_once".into() },
        ],
    }
}

fn kinds(log: &Arc<Mutex<Box<dyn SessionLog>>>, s: &str) -> Vec<(String, Value)> {
    log.lock().unwrap().read(s, None, 100).unwrap().into_iter().map(|r| (r.kind, r.entry)).collect()
}

type SharedLog = Arc<Mutex<Box<dyn SessionLog>>>;

fn setup() -> (Arc<Conversations>, Arc<FakeRuntime>, SharedLog) {
    let rt = Arc::new(FakeRuntime::default());
    let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    (Conversations::new(rt.clone(), log.clone()), rt, log)
}

#[test]
fn a_turn_is_recorded_once_with_the_agent_text_merged() {
    let (c, rt, log) = setup();
    assert!(c.start("web/a", &spec(), Value::Null).unwrap());
    assert!(!c.start("web/a", &spec(), Value::Null).unwrap(), "動いていれば始め直さない");
    let sink = rt.sinks.lock().unwrap()[0].clone();
    sink(AgentEvent::Ready { agent_session: "s-1".into(), loaded: false });
    c.send("web/a", "hello").unwrap();
    assert!(c.status()[0].running);
    sink(AgentEvent::Text("受け取り".into()));
    sink(AgentEvent::Text("ました".into()));
    sink(AgentEvent::TurnEnd { stop_reason: "end_turn".into() });
    assert!(!c.status()[0].running);
    let rows = kinds(&log, "web/a");
    assert_eq!(
        rows,
        [
            ("acp".to_string(), json!({ "agentSession": "s-1", "loaded": false })),
            ("user".to_string(), json!({ "text": "hello" })),
            ("agent".to_string(), json!({ "text": "受け取りました" })),
            ("turn".to_string(), json!({ "stopReason": "end_turn" })),
        ]
    );
    assert_eq!(*rt.prompts.lock().unwrap(), ["hello"]);
}

#[test]
fn a_new_worktree_restarts_an_idle_conversation_there_and_refuses_while_a_turn_runs() {
    // CLI の worktree.attach で関連付け直したあとに送ると、前のワークツリーのエージェントに届かない
    let (c, rt, _log) = setup();
    assert!(c.start("web/a", &spec(), Value::Null).unwrap());
    let sink = rt.sinks.lock().unwrap()[0].clone();
    sink(AgentEvent::Ready { agent_session: "s-1".into(), loaded: false });
    c.send("web/a", "hello").unwrap();
    let moved = AgentSpec { cwd: "/other".into(), ..spec() };
    assert!(c.start("web/a", &moved, Value::Null).is_err(), "ターンの途中は断る");
    assert_eq!(*rt.stopped.lock().unwrap(), 0);
    sink(AgentEvent::TurnEnd { stop_reason: "end_turn".into() });
    assert!(c.start("web/a", &moved, Value::Null).unwrap(), "新しい場所で起動し直す");
    assert_eq!(*rt.stopped.lock().unwrap(), 1);
    assert_eq!(rt.loads.lock().unwrap().last().cloned().flatten().as_deref(), Some("s-1"), "会話は戻す");
    assert!(!c.start("web/a", &moved, Value::Null).unwrap());
}

#[test]
fn permissions_follow_the_decider_and_ask_waits_for_an_answer() {
    let (c, rt, log) = setup();
    c.set_decider(Arc::new(|ctx: &Value, a: &PermissionAsk| {
        assert_eq!(ctx["task"], "web/a", "開始時の文脈が届く");
        match a.raw_input.as_ref().and_then(|r| r["command"].as_str()) {
            Some(c) if c.starts_with("rm -rf") => Verdict::Deny("rm -rf は拒否".into()),
            Some("npm test") => Verdict::Allow("npm test は許可".into()),
            _ => Verdict::Ask,
        }
    }));
    c.start("web/a", &spec(), json!({ "task": "web/a" })).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    let answers = Arc::new(Mutex::new(vec![]));
    let reply = |a: &Arc<Mutex<Vec<Option<String>>>>| {
        let a = a.clone();
        Box::new(move |o: Option<String>| a.lock().unwrap().push(o)) as crate::agent::Reply
    };
    sink(AgentEvent::Permission { ask: ask("rm -rf build"), reply: reply(&answers) });
    sink(AgentEvent::Permission { ask: ask("npm test"), reply: reply(&answers) });
    sink(AgentEvent::Permission { ask: ask("ls"), reply: reply(&answers) });
    assert_eq!(
        *answers.lock().unwrap(),
        [Some("no".to_string()), Some("ok".to_string())],
        "聞くものは答えるまで返さない"
    );
    let pending = c.pending_list();
    assert_eq!(pending.len(), 1);
    c.answer(pending[0].id, true).unwrap();
    assert_eq!(answers.lock().unwrap().last(), Some(&Some("ok".to_string())));
    assert!(c.answer(pending[0].id, true).is_err(), "2 度は答えられない");

    let resolves: Vec<(bool, String)> = kinds(&log, "web/a")
        .into_iter()
        .filter(|(k, _)| k == "resolve")
        .map(|(_, e)| (e["allow"].as_bool().unwrap(), e["by"].as_str().unwrap().to_string()))
        .collect();
    assert_eq!(resolves, [(false, "auto".to_string()), (true, "auto".to_string()), (true, "user".to_string())]);
}

#[test]
fn without_a_decider_everything_is_asked_and_stop_cancels_what_waits() {
    let (c, rt, log) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    let got = Arc::new(Mutex::new(vec![]));
    let g = got.clone();
    sink(AgentEvent::Permission { ask: ask("npm test"), reply: Box::new(move |o| g.lock().unwrap().push(o)) });
    assert!(got.lock().unwrap().is_empty(), "差し込まれるまでは全部人に聞く");
    c.stop("web/a").unwrap();
    assert_eq!(*got.lock().unwrap(), [None], "止めると、待っていた権限は取り消す");
    let (kind, entry) = kinds(&log, "web/a").pop().unwrap();
    assert_eq!((kind.as_str(), &entry["allow"]), ("resolve", &json!(false)), "画面の承認待ちも消す");
    assert_eq!(*rt.stopped.lock().unwrap(), 1);
    assert!(c.send("web/a", "x").is_err());
}

#[test]
fn cancel_withdraws_what_waits_in_that_session_only() {
    let (c, rt, log) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    c.start("web/b", &spec(), Value::Null).unwrap();
    let sinks = rt.sinks.lock().unwrap().clone();
    let got = Arc::new(Mutex::new(vec![]));
    for sink in &sinks {
        let g = got.clone();
        sink(AgentEvent::Permission { ask: ask("npm test"), reply: Box::new(move |o| g.lock().unwrap().push(o)) });
    }
    c.cancel("web/a").unwrap();
    assert_eq!(*got.lock().unwrap(), [None], "止めた会話の権限だけ取り消す");
    assert_eq!(c.pending_list().iter().map(|p| p.session.as_str()).collect::<Vec<_>>(), ["web/b"]);
    let (kind, entry) = kinds(&log, "web/a").pop().unwrap();
    assert_eq!((kind.as_str(), &entry["allow"], &entry["by"]), ("resolve", &json!(false), &json!("user")));
    assert_eq!(*rt.stopped.lock().unwrap(), 0, "止めるのはターンだけで、エージェントは止めない");
}

#[test]
fn restarting_loads_the_recorded_agent_session() {
    let (c, rt, log) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    rt.sinks.lock().unwrap()[0](AgentEvent::Ready { agent_session: "s-9".into(), loaded: false });
    c.stop("web/a").unwrap();
    // 起動し直したアプリの代わりに、同じ記録で新しい持ち主を作る
    c.start("web/a", &spec(), Value::Null).unwrap();
    assert_eq!(*rt.loads.lock().unwrap(), [None, Some("s-9".to_string())]);
    let sink = rt.sinks.lock().unwrap()[1].clone();
    sink(AgentEvent::Text("流し直した過去の会話".into()));
    sink(AgentEvent::Ready { agent_session: "s-9".into(), loaded: true });
    sink(AgentEvent::Text("新しい発言".into()));
    sink(AgentEvent::TurnEnd { stop_reason: "end_turn".into() });

    let out = agent_commands::run(&c, "agent.status", json!({})).unwrap();
    assert_eq!(out[0]["agentSession"], "s-9");
    let texts: Vec<String> = kinds(&log, "web/a")
        .into_iter()
        .filter(|(k, _)| k == "agent")
        .map(|(_, e)| e["text"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(texts, ["新しい発言"], "戻すときに流し直した過去の会話は記録しない");
    assert_eq!(
        agent_commands::run(&c, "agent.start", json!({ "session": "x", "program": "p", "cwd": "rel" }))
            .unwrap_err()
            .code,
        asterism_kernel::error::ErrorCode::InvalidArgs
    );
}

#[test]
fn keychain_references_are_passed_as_written_for_the_wrapper_to_read() {
    let (c, rt, _) = setup();
    let out = agent_commands::run(
        &c,
        "agent.start",
        json!({ "session": "web/a", "program": "p", "cwd": "/w", "env": { "PLAIN": "1", "TOKEN": "keychain:github" } }),
    )
    .unwrap();
    assert_eq!(out, json!({ "started": true }));
    let pair = |k: &str, v: &str| (k.to_string(), v.to_string());
    assert_eq!(rt.envs.lock().unwrap()[0], [pair("PLAIN", "1"), pair("TOKEN", "keychain:github")]);
}

#[test]
fn the_user_row_comes_first_a_busy_turn_refuses_and_thoughts_and_tools_are_recorded() {
    let (c, rt, log) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    sink(AgentEvent::Ready { agent_session: "s-1".into(), loaded: false });
    c.send("web/a", "do it").unwrap();
    assert!(c.send("web/a", "again").unwrap_err().contains("応答の途中"));
    sink(AgentEvent::Thought("考え".into()));
    sink(AgentEvent::Thought("中".into()));
    sink(AgentEvent::Text("やります".into()));
    sink(AgentEvent::Tool {
        id: "t1".into(),
        kind: Some("execute".into()),
        title: Some("ls".into()),
        status: Some("pending".into()),
    });
    sink(AgentEvent::Tool { id: "t1".into(), kind: None, title: None, status: Some("completed".into()) });
    sink(AgentEvent::TurnEnd { stop_reason: "end_turn".into() });
    let ks: Vec<String> = kinds(&log, "web/a").into_iter().map(|(k, _)| k).collect();
    assert_eq!(ks, ["acp", "user", "thought", "agent", "tool", "tool", "turn"]);
    c.send("web/a", "next").unwrap();
}

#[test]
fn a_turn_that_fails_ends_the_turn_so_the_next_send_is_accepted() {
    let (c, rt, _) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    sink(AgentEvent::Ready { agent_session: "s-1".into(), loaded: false });
    c.send("web/a", "do it").unwrap();
    sink(AgentEvent::Failed("API Error: 529 overloaded".into()));
    c.send("web/a", "again").unwrap();
}

#[test]
fn a_notice_is_its_own_row_and_keeps_the_turn_going() {
    let (c, rt, log) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    c.send("web/a", "do it").unwrap();
    sink(AgentEvent::Notice("モデルを当てられませんでした".into()));
    // 画面が error の行でタスクを「エラー」にしないよう、別の種類で書く
    assert_eq!(
        kinds(&log, "web/a").last().unwrap(),
        &("notice".to_string(), json!({ "message": "モデルを当てられませんでした" }))
    );
    assert!(c.send("web/a", "again").unwrap_err().contains("応答の途中"), "ターンは続いている");
}

#[test]
fn a_notice_already_recorded_for_the_resumed_agent_session_is_not_added_again() {
    let (c, rt, log) = setup();
    let notices = |log: &SharedLog| kinds(log, "web/a").into_iter().filter(|(k, _)| k == "notice").count();
    let effort = || AgentEvent::Notice("このエージェントは推論の強さを選べません".into());
    // 旧版で作った会話（acp の行だけがあり、知らせは書いていない）
    c.start("web/a", &spec(), Value::Null).unwrap();
    rt.sinks.lock().unwrap()[0](AgentEvent::Ready { agent_session: "s-1".into(), loaded: false });
    c.stop("web/a").unwrap();
    // 再開して、まだ記録に無ければ 1 回書く
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[1].clone();
    sink(AgentEvent::Ready { agent_session: "s-1".into(), loaded: true });
    sink(effort());
    assert_eq!(notices(&log), 1, "再開で未記録なら書く");
    c.stop("web/a").unwrap();
    // もう一度再開しても、同じセッションに書いた同じ知らせは増やさない
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[2].clone();
    sink(AgentEvent::Ready { agent_session: "s-1".into(), loaded: true });
    sink(effort());
    assert_eq!(notices(&log), 1, "再開で記録済みなら書かない");
    // 新しいセッション（戻せなかったときなど）では、また 1 回書く
    sink(AgentEvent::Ready { agent_session: "s-2".into(), loaded: false });
    sink(effort());
    assert_eq!(notices(&log), 2, "新しいセッションでは書く");
}

#[test]
fn a_listener_gets_the_pending_text_first_then_rows_chunks_and_status() {
    let (c, rt, _) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    c.send("web/a", "hi").unwrap();
    sink(AgentEvent::Text("途中".into()));
    let got = Arc::new(Mutex::new(Vec::<String>::new()));
    let g = got.clone();
    let id = c.attach(Arc::new(move |m: &ConvMessage| {
        g.lock().unwrap().push(match m {
            ConvMessage::Row { kind, seq, .. } => format!("row {kind} {seq}"),
            ConvMessage::Chunk { kind, text, .. } => format!("chunk {kind} {text}"),
            ConvMessage::Status { running, .. } => format!("status {running}"),
        });
        true
    }));
    assert_eq!(c.status()[0].listeners, 1);
    sink(AgentEvent::Text("の続き".into()));
    sink(AgentEvent::TurnEnd { stop_reason: "end_turn".into() });
    c.detach(id);
    sink(AgentEvent::Text("外した後".into()));
    assert_eq!(
        *got.lock().unwrap(),
        ["chunk agent 途中", "status true", "chunk agent の続き", "row agent 2", "row turn 3", "status false"],
        "たまりが最初、行は seq つき、外した後は届かない"
    );
    assert_eq!(c.status()[0].listeners, 0);
}

#[test]
fn permission_ids_do_not_repeat_within_a_conversation_after_a_restart() {
    let (c, rt, log) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    rt.sinks.lock().unwrap()[0](AgentEvent::Permission { ask: ask("a"), reply: Box::new(|_| {}) });
    rt.sinks.lock().unwrap()[0](AgentEvent::Permission { ask: ask("b"), reply: Box::new(|_| {}) });
    c.stop("web/a").unwrap();
    // 起動し直したアプリの代わりに、同じ記録で新しい持ち主を作る（番号の連番は 1 に戻る）
    let c2 = Conversations::new(rt.clone(), log.clone());
    c2.start("web/a", &spec(), Value::Null).unwrap();
    rt.sinks.lock().unwrap()[1](AgentEvent::Permission { ask: ask("c"), reply: Box::new(|_| {}) });
    let ids: Vec<u64> = kinds(&log, "web/a")
        .into_iter()
        .filter(|(k, _)| k == "permission")
        .map(|(_, e)| e["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, [1, 2, 3], "画面は番号で要求を見分けるので、同じ会話の中では重ねない");
}

#[test]
fn the_observer_hears_asked_permissions_turn_ends_and_errors_with_the_context() {
    use crate::conversations::Happening;
    let (c, rt, _) = setup();
    let heard = Arc::new(Mutex::new(vec![]));
    let h = heard.clone();
    c.set_observer(Arc::new(move |what, session, ctx, detail| {
        h.lock().unwrap().push((what, session.to_string(), ctx["agent"].clone(), detail.clone()));
    }));
    c.set_decider(Arc::new(|_, a: &PermissionAsk| {
        if a.title.as_deref() == Some("ls を実行") { Verdict::Allow("rule".into()) } else { Verdict::Ask }
    }));
    c.start("web/a", &spec(), json!({ "agent": "claude" })).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    sink(AgentEvent::Permission { ask: ask("ls"), reply: Box::new(|_| {}) });
    sink(AgentEvent::Permission { ask: ask("npm test"), reply: Box::new(|_| {}) });
    sink(AgentEvent::TurnEnd { stop_reason: "end_turn".into() });
    sink(AgentEvent::Failed("落ちた".into()));
    let got = heard.lock().unwrap().clone();
    let kinds: Vec<Happening> = got.iter().map(|(w, ..)| *w).collect();
    assert_eq!(
        kinds,
        [Happening::ApprovalRequested, Happening::TurnFinished, Happening::Error],
        "ルールで決まったものは聞かない"
    );
    assert!(got.iter().all(|(_, s, agent, _)| s == "web/a" && agent == "claude"));
    assert_eq!(got[0].3["request"]["title"], "npm test を実行");
    assert_eq!(got[2].3["message"], "落ちた");
}

#[test]
fn a_start_failure_is_an_error_for_hooks_and_notifications_too() {
    use crate::conversations::Happening;
    struct Broken;
    impl AgentRuntime for Broken {
        fn start(&self, _: &AgentSpec, _: Option<&str>, _: AgentSink) -> Result<Box<dyn AgentHandle>, String> {
            Err("npx が見つかりません".into())
        }
    }
    let log: SharedLog = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    let c = Conversations::new(Arc::new(Broken), log.clone());
    let heard = Arc::new(Mutex::new(vec![]));
    let h = heard.clone();
    c.set_observer(Arc::new(move |what, _, ctx, detail| {
        h.lock().unwrap().push((what, ctx["agent"].clone(), detail.clone()))
    }));
    assert!(c.start("web/a", &spec(), json!({ "agent": "codex" })).is_err());
    let got = heard.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    assert_eq!(
        (got[0].0, got[0].1.clone()),
        (Happening::Error, json!("codex")),
        "まだ会話が無くても、始めたときの文脈が届く"
    );
    assert!(got[0].2["message"].as_str().unwrap().contains("npx"));
    assert_eq!(kinds(&log, "web/a")[0].0, "error");
}

#[test]
fn two_windows_see_the_same_rows_and_an_answer_from_one_reaches_both() {
    let (c, rt, _) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    let window = |open: Arc<Mutex<bool>>| {
        let got = Arc::new(Mutex::new(Vec::<String>::new()));
        let g = got.clone();
        let id = c.attach(Arc::new(move |m: &ConvMessage| {
            if let ConvMessage::Row { kind, entry, .. } = m {
                g.lock().unwrap().push(format!("{kind} {}", entry.get("by").and_then(Value::as_str).unwrap_or("")));
            }
            *open.lock().unwrap()
        }));
        (id, got)
    };
    let (a_open, b_open) = (Arc::new(Mutex::new(true)), Arc::new(Mutex::new(true)));
    let (_, a) = window(a_open.clone());
    let (_, b) = window(b_open.clone());
    assert_eq!(c.status()[0].listeners, 2);
    sink(AgentEvent::Permission { ask: ask("npm test"), reply: Box::new(|_| {}) });
    // 片方のウィンドウ（a）で答える
    let id = c.pending_list()[0].id;
    c.answer(id, true).unwrap();
    assert_eq!(*a.lock().unwrap(), ["permission ", "resolve user"]);
    assert_eq!(*b.lock().unwrap(), *a.lock().unwrap(), "もう片方のウィンドウにも同じ行が届く");
    // b のウィンドウを閉じた（送れなくなった）ら、その受け口は外れ、a には届き続ける
    *b_open.lock().unwrap() = false;
    sink(AgentEvent::TurnEnd { stop_reason: "end_turn".into() });
    assert_eq!(c.status()[0].listeners, 1);
    assert_eq!(a.lock().unwrap().last().unwrap(), "turn ");
}

#[test]
fn stop_keeps_unwritten_text_and_drops_the_stopped_agents_late_failure() {
    use crate::conversations::Happening;
    let (c, rt, log) = setup();
    let heard = Arc::new(Mutex::new(vec![]));
    let h = heard.clone();
    c.set_observer(Arc::new(move |what, _, _, _| h.lock().unwrap().push(what)));
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    sink(AgentEvent::Text("途中まで".into()));
    c.stop("web/a").unwrap();
    // 止めたプロセスが、接続が切れたことを失敗として送ってくる
    sink(AgentEvent::Failed("接続が切れた".into()));
    sink(AgentEvent::Exit);
    assert_eq!(kinds(&log, "web/a"), [("agent".to_string(), json!({ "text": "途中まで" }))]);
    assert!(heard.lock().unwrap().iter().all(|w| *w != Happening::Error));
}

#[test]
fn a_crashed_agent_leaves_no_permission_waiting() {
    let (c, rt, log) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let sink = rt.sinks.lock().unwrap()[0].clone();
    sink(AgentEvent::Permission { ask: ask("npm test"), reply: Box::new(|_| {}) });
    assert_eq!(c.pending_list().len(), 1);
    sink(AgentEvent::Exit);
    assert!(c.pending_list().is_empty());
    let resolve = kinds(&log, "web/a").into_iter().find(|(k, _)| k == "resolve").unwrap().1;
    assert_eq!((resolve["allow"].as_bool(), resolve["by"].as_str()), (Some(false), Some("auto")));
}

#[test]
fn a_late_exit_from_a_stopped_agent_does_not_end_the_restarted_one() {
    let (c, rt, _) = setup();
    c.start("web/a", &spec(), Value::Null).unwrap();
    let old = rt.sinks.lock().unwrap()[0].clone();
    c.stop("web/a").unwrap();
    assert!(c.start("web/a", &spec(), Value::Null).unwrap());
    old(AgentEvent::Exit);
    assert!(!c.start("web/a", &spec(), Value::Null).unwrap(), "前のプロセスの終了で、起動し直した会話を終わりにしない");
}

#[test]
fn stopping_in_the_middle_of_a_turn_ends_the_turn_for_the_screen() {
    let (c, rt, log) = setup();
    let heard = Arc::new(Mutex::new(vec![]));
    let h = heard.clone();
    c.attach(Arc::new(move |m: &ConvMessage| {
        if let ConvMessage::Status { running, .. } = m {
            h.lock().unwrap().push(*running);
        }
        true
    }));
    c.start("web/a", &spec(), Value::Null).unwrap();
    c.send("web/a", "hello").unwrap();
    c.stop("web/a").unwrap();
    // 止めた後のイベント（ターンの終わり）は捨てるので、止めたときに画面の「実行中」を終わらせる
    rt.sinks.lock().unwrap()[0](AgentEvent::TurnEnd { stop_reason: "cancelled".into() });
    assert_eq!(heard.lock().unwrap().last(), Some(&false));
    let turns: Vec<Value> = kinds(&log, "web/a").into_iter().filter(|(k, _)| k == "turn").map(|(_, e)| e).collect();
    assert_eq!(turns, [json!({ "stopReason": "cancelled" })]);
}
