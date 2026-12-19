//! src/bin/fake-acp-agent.rs（stdio で ACP v1 を話す偽のエージェント）を、本物の adapter と会話の持ち主で動かす。

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use asterism_adapter_acp::AcpRuntime;
use asterism_session::{
    agent::{AgentSpec, McpServerSpec, PermissionAsk},
    conversations::{Conversations, Verdict},
    log::{MemorySessionLog, SessionLog},
};
use serde_json::{Value, json};

/// cargo が作った偽のエージェント（src/bin/fake-acp-agent.rs）。
fn fake_agent() -> String {
    env!("CARGO_BIN_EXE_fake-acp-agent").to_string()
}

fn eventually(what: &str, mut ok: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < Duration::from_secs(10), "{what} にならない");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn rows(log: &Arc<Mutex<Box<dyn SessionLog>>>) -> Vec<(String, Value)> {
    log.lock().unwrap().read("web/a", None, 100).unwrap().into_iter().map(|r| (r.kind, r.entry)).collect()
}

fn agent_texts(log: &Arc<Mutex<Box<dyn SessionLog>>>) -> Vec<String> {
    rows(log).into_iter().filter(|(k, _)| k == "agent").map(|(_, e)| e["text"].as_str().unwrap().to_string()).collect()
}

#[test]
fn a_fake_agent_talks_asks_for_permission_and_is_loaded_again_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let spec = AgentSpec {
        program: fake_agent(),
        args: vec![],
        env: vec![],
        cwd: dir.path().to_path_buf(),
        mcp_servers: vec![],
        model: None,
        effort: None,
    };
    let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    let c = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
    c.set_decider(Arc::new(|_: &Value, a: &PermissionAsk| {
        let cmd = a.raw_input.as_ref().and_then(|r| r["command"].as_str()).unwrap_or("");
        if cmd.starts_with("rm -rf") && a.title.as_deref().is_some_and(|t| t.contains("deny-me")) {
            Verdict::Deny("テスト: rm -rf は拒否".into())
        } else {
            Verdict::Ask
        }
    }));
    c.start("web/a", &spec, json!({ "task": "web/a" })).unwrap();
    eventually("セッションができる", || rows(&log).iter().any(|(k, _)| k == "acp"));

    c.send("web/a", "hello").unwrap();
    eventually("ターンが終わる", || rows(&log).iter().any(|(k, _)| k == "turn"));
    assert_eq!(agent_texts(&log), ["受け取りました: hello"]);

    // 承認ルールで決まらないものは人に聞き、答えるまで進まない
    c.send("web/a", "please permission").unwrap();
    eventually("権限の答えを待つ", || !c.pending_list().is_empty());
    let p = c.pending_list().remove(0);
    assert_eq!(p.ask.kind.as_deref(), Some("execute"));
    assert_eq!(p.ask.raw_input.as_ref().unwrap()["command"], "rm -rf build");
    assert_eq!(p.ask.options.iter().map(|o| o.kind.as_str()).collect::<Vec<_>>(), ["allow_once", "reject_once"]);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(rows(&log).iter().filter(|(k, _)| k == "turn").count(), 1, "答えるまでターンは終わらない");
    c.answer(p.id, true).unwrap();
    eventually("2 つ目のターンが終わる", || rows(&log).iter().filter(|(k, _)| k == "turn").count() == 2);
    assert_eq!(agent_texts(&log).last().unwrap(), " / 権限の答え: allow");
    let tools: Vec<Value> = rows(&log).into_iter().filter(|(k, _)| k == "tool").map(|(_, e)| e).collect();
    assert_eq!(tools.len(), 2, "ツール呼び出しの始まりと更新");
    assert_eq!((tools[0]["kind"].as_str(), tools[0]["status"].as_str()), (Some("execute"), Some("pending")));
    assert_eq!(tools[1]["status"].as_str(), Some("completed"));
    assert!(rows(&log).iter().any(|(k, e)| k == "thought" && e["text"] == "考え中"));
    let resolve = rows(&log).into_iter().find(|(k, _)| k == "resolve").unwrap().1;
    assert_eq!((resolve["allow"].as_bool(), resolve["by"].as_str()), (Some(true), Some("user")));

    // 止めて、同じ記録で始め直すと、前のエージェントのセッションを session/load で戻す
    let agent_session = rows(&log).into_iter().find(|(k, _)| k == "acp").unwrap().1["agentSession"].clone();
    c.stop("web/a").unwrap();
    let again = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
    again.start("web/a", &spec, Value::Null).unwrap();
    eventually("戻した", || again.status().first().is_some_and(|s| s.agent_session.is_some()));
    again.send("web/a", "after restart").unwrap();
    eventually("3 つ目のターン", || rows(&log).iter().filter(|(k, _)| k == "turn").count() == 3);
    assert_eq!(
        again.status()[0].agent_session.as_ref().map(|s| json!(s)),
        Some(agent_session.clone()),
        "同じセッションに戻した"
    );
    let texts = agent_texts(&log);
    assert!(
        !texts.iter().any(|t| t.starts_with("続きから: ")),
        "戻すときに流し直した過去の会話は記録しない: {texts:?}"
    );
    assert_eq!(texts.last().unwrap(), "受け取りました: after restart");
    again.stop("web/a").unwrap();
}

#[test]
fn mcp_servers_are_handed_to_the_agent_when_the_session_is_made() {
    let dir = tempfile::tempdir().unwrap();
    let server = |name: &str| McpServerSpec {
        name: name.into(),
        command: "npx".into(),
        args: vec!["-y".into()],
        env: Default::default(),
    };
    let spec = AgentSpec {
        program: fake_agent(),
        args: vec![],
        env: vec![],
        cwd: dir.path().to_path_buf(),
        mcp_servers: vec![server("playwright"), server("docs")],
        model: None,
        effort: None,
    };
    let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    let c = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
    c.start("web/a", &spec, json!({})).unwrap();
    eventually("セッションができる", || rows(&log).iter().any(|(k, _)| k == "acp"));
    c.send("web/a", "mcp").unwrap();
    eventually("ターンが終わる", || rows(&log).iter().any(|(k, _)| k == "turn"));
    assert_eq!(agent_texts(&log), ["受け取りました: mcp / MCP: playwright,docs"]);
    c.stop("web/a").unwrap();
}

#[test]
fn the_chosen_model_and_effort_are_set_and_values_the_agent_does_not_offer_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    let run = |model: &str, effort: &str| {
        let spec = AgentSpec {
            program: fake_agent(),
            args: vec![],
            env: vec![],
            cwd: dir.path().to_path_buf(),
            mcp_servers: vec![],
            model: Some(model.into()),
            effort: Some(effort.into()),
        };
        let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
        let c = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
        c.start("web/a", &spec, json!({})).unwrap();
        eventually("セッションができる", || rows(&log).iter().any(|(k, _)| k == "acp"));
        c.send("web/a", "config").unwrap();
        eventually("ターンが終わる", || rows(&log).iter().any(|(k, _)| k == "turn"));
        c.stop("web/a").unwrap();
        // 起動し直して session/load で戻したら当て直す。知らせは増やさない
        c.start("web/a", &spec, json!({})).unwrap();
        c.send("web/a", "config").unwrap();
        eventually("2 回目のターンが終わる", || rows(&log).iter().filter(|(k, _)| k == "turn").count() == 2);
        c.stop("web/a").unwrap();
        // 当てられなかった知らせは notice の行（error にすると画面がタスクを「エラー」にする）
        let errors: Vec<String> =
            rows(&log).into_iter().filter(|(k, _)| k == "notice").map(|(_, e)| e["message"].to_string()).collect();
        (agent_texts(&log), errors)
    };
    let (texts, errors) = run("fake-large", "high");
    assert_eq!(
        texts, ["受け取りました: config / model=fake-large effort=high"; 2],
        "最初の発言より先に当てる。起動し直しても"
    );
    assert!(errors.is_empty(), "{errors:?}");
    let (texts, errors) = run("gpt-x", "xhigh");
    assert_eq!(texts, ["受け取りました: config / model=fake-small effort=low"; 2], "選択肢に無い値は送らない");
    assert_eq!(errors.len(), 2, "黙って既定で動かさない: {errors:?}");
    assert!(errors[0].contains("gpt-x") && errors[1].contains("xhigh"), "{errors:?}");
}

#[test]
fn the_effort_is_checked_against_the_options_of_the_model_just_set() {
    // 推論の強さの選択肢はモデルで変わる（fake-small: low・high、fake-large: high・max）。当てたモデルの返事の一覧で判定する
    let dir = tempfile::tempdir().unwrap();
    let run = |model: &str, effort: &str| {
        let spec = AgentSpec {
            program: fake_agent(),
            args: vec![],
            env: vec![],
            cwd: dir.path().to_path_buf(),
            mcp_servers: vec![],
            model: Some(model.into()),
            effort: Some(effort.into()),
        };
        let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
        let c = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
        c.start("web/a", &spec, json!({})).unwrap();
        eventually("セッションができる", || rows(&log).iter().any(|(k, _)| k == "acp"));
        c.send("web/a", "config").unwrap();
        eventually("ターンが終わる", || rows(&log).iter().any(|(k, _)| k == "turn"));
        c.stop("web/a").unwrap();
        let notices: Vec<String> =
            rows(&log).into_iter().filter(|(k, _)| k == "notice").map(|(_, e)| e["message"].to_string()).collect();
        (agent_texts(&log), notices)
    };
    let (texts, notices) = run("fake-large", "max");
    assert_eq!(texts, ["受け取りました: config / model=fake-large effort=max"], "既定のモデルに無い段階でも当てる");
    assert!(notices.is_empty(), "{notices:?}");
    let (texts, notices) = run("fake-large", "low");
    assert_eq!(texts, ["受け取りました: config / model=fake-large effort=high"], "当てたモデルに無い段階は送らない");
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("選べるもの: high, max"), "{notices:?}");
}

#[test]
fn a_conversation_from_an_older_version_gets_the_effort_notice_once_when_resumed() {
    // 旧版は戻した会話（session/load）で知らせなかったので、記録に知らせが無い会話がある（ここでは推論の強さなしで始めて作る）
    let dir = tempfile::tempdir().unwrap();
    let spec = |effort: Option<&str>| AgentSpec {
        program: fake_agent(),
        args: vec![],
        env: vec![],
        cwd: dir.path().to_path_buf(),
        mcp_servers: vec![],
        model: None,
        effort: effort.map(String::from),
    };
    let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    let c = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
    let notices = || rows(&log).iter().filter(|(k, _)| k == "notice").count();
    let turn = |effort: Option<&str>, n: usize| {
        c.start("web/a", &spec(effort), json!({})).unwrap();
        c.send("web/a", "config").unwrap();
        eventually("ターンが終わる", || rows(&log).iter().filter(|(k, _)| k == "turn").count() == n);
        c.stop("web/a").unwrap();
    };
    turn(None, 1);
    assert_eq!(notices(), 0);
    turn(Some("xhigh"), 2);
    assert_eq!(notices(), 1, "再開で未記録なら知らせる");
    turn(Some("xhigh"), 3);
    assert_eq!(notices(), 1, "再開で記録済みなら増やさない");
    assert_eq!(rows(&log).iter().filter(|(k, _)| k == "acp").count(), 1, "同じセッションを戻している");
}

#[test]
fn an_agent_that_fails_session_new_and_keeps_running_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    // initialize には答え、session/new はエラーで返し、stdin が閉じても終わらない
    let reply = r#"read l; id=$(echo "$l" | sed -E 's/^[^}]*"id":("[^"]*"|[0-9]+).*/\1/'); printf '%s\n' "$1" | sed "s/ID/$id/""#;
    let script = format!(
        r#"say() {{ {reply}; }}; say '{{"jsonrpc":"2.0","id":ID,"result":{{"protocolVersion":1,"agentCapabilities":{{}}}}}}'; say '{{"jsonrpc":"2.0","id":ID,"error":{{"code":-32603,"message":"no session"}}}}'; sleep 30"#
    );
    let spec = AgentSpec {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script],
        env: vec![],
        cwd: dir.path().to_path_buf(),
        mcp_servers: vec![],
        model: None,
        effort: None,
    };
    let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    let c = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
    c.start("web/a", &spec, json!({})).unwrap();
    eventually("失敗が記録される", || {
        rows(&log).iter().any(|(k, e)| k == "error" && e.to_string().contains("no session"))
    });
    eventually("終わった", || c.status()[0].exited);
}

/// Finder から起動した .app の PATH には Homebrew の npx も node も無い。探すフォルダを渡せば、名前だけの program も、
/// その中で名前で呼ぶもの（npx の `#!/usr/bin/env node`）も見つかる
#[test]
fn a_program_by_name_is_found_in_the_given_search_dirs_and_its_children_see_them_too() {
    use std::os::unix::fs::PermissionsExt;
    let bin = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(fake_agent(), bin.path().join("fake-node")).unwrap();
    let npx = bin.path().join("fake-npx");
    std::fs::write(&npx, "#!/bin/sh\nexec fake-node \"$@\"\n").unwrap();
    std::fs::set_permissions(&npx, std::fs::Permissions::from_mode(0o755)).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let spec = AgentSpec {
        program: "fake-npx".into(),
        args: vec![],
        env: vec![],
        cwd: dir.path().to_path_buf(),
        mcp_servers: vec![],
        model: None,
        effort: None,
    };
    let path = std::env::join_paths([bin.path().to_path_buf(), "/usr/bin".into(), "/bin".into()]).unwrap();
    let runtime = AcpRuntime::with_path(move || Some(path.clone()));
    let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    let c = Conversations::new(Arc::new(runtime), log.clone());
    c.start("web/a", &spec, json!({})).unwrap();
    eventually("セッションができる", || rows(&log).iter().any(|(k, _)| k == "acp"));
    c.stop("web/a").unwrap();
}

#[test]
fn cancel_stops_a_slow_turn() {
    let dir = tempfile::tempdir().unwrap();
    let spec = AgentSpec {
        program: fake_agent(),
        args: vec![],
        env: vec![],
        cwd: dir.path().to_path_buf(),
        mcp_servers: vec![],
        model: None,
        effort: None,
    };
    let log: Arc<Mutex<Box<dyn SessionLog>>> = Arc::new(Mutex::new(Box::new(MemorySessionLog::default())));
    let c = Conversations::new(Arc::new(AcpRuntime::default()), log.clone());
    c.start("web/a", &spec, json!({})).unwrap();
    eventually("セッションができる", || rows(&log).iter().any(|(k, _)| k == "acp"));
    c.send("web/a", "slow").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    c.cancel("web/a").unwrap();
    eventually("ターンが終わる", || rows(&log).iter().any(|(k, _)| k == "turn"));
    let turn = rows(&log).into_iter().find(|(k, _)| k == "turn").unwrap().1;
    assert_eq!(turn["stopReason"], "cancelled");
    c.stop("web/a").unwrap();
}
