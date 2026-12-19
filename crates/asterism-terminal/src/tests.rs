//! 偽の PTY で、持ち主の決まり（付け直しではコマンドを流さない・外しても止めない・末尾・前面のコマンド）を確かめる。

use std::sync::{Arc, Mutex};

use serde_json::json;

use crate::{
    agent::{AgentChange, AgentState},
    commands,
    pty::{ExitFn, Listening, OutputFn, Pty, PtyProcess, SpawnSpec},
    terminals::{Output, TAIL_BYTES, Terminals, decode_tail},
};

/// 書いたものを覚え、出力と終了を外から起こせる偽の PTY。
#[derive(Default)]
struct FakePty {
    spawned: Mutex<Vec<String>>,
    envs: Mutex<Vec<Vec<(String, String)>>>,
    written: Arc<Mutex<Vec<String>>>,
    hung: Arc<Mutex<Vec<u32>>>,
    front: Arc<Mutex<Option<String>>>,
    /// 前面のプロセスグループ（`foreground_group`）
    group: Arc<Mutex<Option<u32>>>,
    /// 次に書かれたら、前面をこれに変える（書いている途中でエージェントが終わった、を起こす）
    front_after_write: Arc<Mutex<Option<Option<String>>>>,
    outputs: Mutex<Vec<(OutputFn, ExitFn)>>,
    /// シェルの行エディタが入力を待っているか（`line_editor_ready`）
    ready: Arc<std::sync::atomic::AtomicBool>,
    /// 今の画面の文字（`screen`）
    screen: Arc<Mutex<Option<String>>>,
}

struct FakeProc {
    pid: u32,
    written: Arc<Mutex<Vec<String>>>,
    hung: Arc<Mutex<Vec<u32>>>,
    front: Arc<Mutex<Option<String>>>,
    group: Arc<Mutex<Option<u32>>>,
    front_after_write: Arc<Mutex<Option<Option<String>>>>,
    ready: Arc<std::sync::atomic::AtomicBool>,
    screen: Arc<Mutex<Option<String>>>,
}

impl PtyProcess for FakeProc {
    fn screen(&self) -> Option<String> {
        self.screen.lock().unwrap().clone()
    }
    fn line_editor_ready(&self) -> Option<crate::pty::ReadyFn> {
        let ready = self.ready.clone();
        Some(Arc::new(move || ready.load(std::sync::atomic::Ordering::SeqCst)))
    }
    fn pid(&self) -> Option<u32> {
        Some(self.pid)
    }
    fn write(&mut self, data: &[u8]) -> Result<(), String> {
        self.written.lock().unwrap().push(String::from_utf8_lossy(data).into_owned());
        // 画面があれば、書いたものを映す（貼り付けた文が入力欄に出る）
        if let Some(screen) = self.screen.lock().unwrap().as_mut() {
            screen.push_str(&String::from_utf8_lossy(data));
        }
        if let Some(front) = self.front_after_write.lock().unwrap().take() {
            *self.front.lock().unwrap() = front;
        }
        Ok(())
    }
    fn resize(&mut self, _: u16, _: u16) -> Result<(), String> {
        Ok(())
    }
    fn foreground(&self) -> Option<String> {
        self.front.lock().unwrap().clone()
    }
    fn foreground_group(&self) -> Option<u32> {
        *self.group.lock().unwrap()
    }
    fn hangup(&mut self) {
        self.hung.lock().unwrap().push(self.pid);
    }
}

impl Pty for FakePty {
    fn spawn(&self, spec: &SpawnSpec, on_output: OutputFn, on_exit: ExitFn) -> Result<Box<dyn PtyProcess>, String> {
        let mut spawned = self.spawned.lock().unwrap();
        spawned.push(spec.program.clone());
        self.envs.lock().unwrap().push(spec.env.clone());
        self.outputs.lock().unwrap().push((on_output, on_exit));
        Ok(Box::new(FakeProc {
            pid: 100 + spawned.len() as u32,
            written: self.written.clone(),
            hung: self.hung.clone(),
            front: self.front.clone(),
            group: self.group.clone(),
            front_after_write: self.front_after_write.clone(),
            ready: self.ready.clone(),
            screen: self.screen.clone(),
        }))
    }
    fn which(&self, names: &[String]) -> Vec<String> {
        names.iter().filter(|n| n.as_str() == "claude").cloned().collect()
    }
    /// 101 番のシェルの子が 5173 を IPv4 と IPv6 で、102 番の子が 3000 を待ち受けている。ほかのシェル（root でないもの）の分も混ぜて返す
    fn listening(&self, roots: &[u32]) -> Vec<Listening> {
        let l = |port, pid, root| Listening { port, pid, command: "node".into(), root };
        [l(5173, 200, 101), l(5173, 200, 101), l(3000, 201, 102), l(8080, 300, 999)]
            .into_iter()
            .filter(|x| roots.contains(&x.root))
            .collect()
    }
}

#[test]
fn ports_are_those_of_the_tasks_own_terminals_in_port_order_without_duplicates() {
    let t = Terminals::new(Arc::new(FakePty::default()));
    let (a, _) = t.open("web/a", "terminal", &spec(), None).unwrap();
    let (b, _) = t.open("web/a", "terminal-2", &spec(), None).unwrap();
    t.open("web/b", "terminal", &spec(), None).unwrap();
    let got = commands::run(&t, "terminal.ports", json!({ "task": "web/a" })).unwrap();
    assert_eq!(
        got,
        json!([
            { "port": 3000, "pid": 201, "command": "node", "terminal": b, "panel": "terminal-2" },
            { "port": 5173, "pid": 200, "command": "node", "terminal": a, "panel": "terminal" },
        ])
    );
    assert_eq!(commands::run(&t, "terminal.ports", json!({ "task": "web/none" })).unwrap(), json!([]));
}

#[test]
fn which_returns_only_the_commands_the_pty_can_start() {
    let t = Terminals::new(Arc::new(FakePty::default()));
    let found = commands::run(&t, "terminal.which", json!({ "commands": ["claude", "gemini"] })).unwrap();
    assert_eq!(found, json!(["claude"]));
}

/// エージェントのフックが届いた（承認待ちが分かる。`agent.prompt` は、これか OSC 7501 が無いと送らない）
fn hooked(t: &Terminals, id: &str, agent: &str) {
    t.set_agent_session(id, crate::saved::AgentSession { agent: agent.into(), id: Some("s".into()) }).unwrap();
}

fn spec() -> SpawnSpec {
    SpawnSpec { cwd: "/w".into(), program: "/bin/sh".into(), args: vec![], env: vec![], cols: 80, rows: 24 }
}

#[test]
fn reopening_attaches_to_the_running_shell_and_never_reruns_the_command() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, created) = t.open("web/a", "terminal-2", &spec(), Some("make deploy")).unwrap();
    assert!(created);
    // 画面の部品が作り直されて（タスクの切り替え・起動し直した画面の配置の復元）同じパネルで開き直す
    let (again, created) = t.open("web/a", "terminal-2", &spec(), Some("make deploy")).unwrap();
    assert_eq!((again.as_str(), created), (id.as_str(), false));
    assert_eq!(*pty.written.lock().unwrap(), ["make deploy\r"], "流すのは新しく起動した 1 回だけ");
    assert_eq!(pty.spawned.lock().unwrap().len(), 1);
    assert!(pty.hung.lock().unwrap().is_empty(), "開き直しで止めない");

    // 別のパネルは別のシェル
    let (other, created) = t.open("web/a", "terminal", &spec(), None).unwrap();
    assert!(created && other != id);
}

#[test]
fn detaching_keeps_the_shell_and_attaching_again_gets_the_tail() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let got = Arc::new(Mutex::new(Vec::<u8>::new()));
    let g = got.clone();
    let (sub, tail) = t
        .attach(
            &id,
            Arc::new(move |o: &Output| {
                if let Output::Data(d) = o {
                    g.lock().unwrap().extend_from_slice(d)
                }
                true
            }),
        )
        .map(|a| (a.listener, a.tail))
        .unwrap();
    assert!(tail.is_empty());
    let (out, exit) = pty.outputs.lock().unwrap()[0].clone();
    out("hello ".as_bytes());
    t.detach(&id, sub);
    out("world".as_bytes());
    assert_eq!(&*got.lock().unwrap(), b"hello ", "外した後は届かない");
    let tail = t.attach(&id, Arc::new(|_: &Output| true)).unwrap().tail;
    assert_eq!(tail, b"hello world", "外していたあいだの分も末尾に残る");
    assert!(pty.hung.lock().unwrap().is_empty());

    exit();
    assert!(t.list()[0].exited);
    let (_, created) = t.open("web/a", "p", &spec(), None).unwrap();
    assert!(created, "終わったシェルは同じパネルで開き直すと新しく起動する");
    assert_eq!(t.list().len(), 1);
}

#[test]
fn the_tail_is_delivered_first_to_a_new_listener() {
    let pty = Arc::new(FakePty::default());
    let t = Arc::new(Terminals::new(pty.clone()));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let (out, _) = pty.outputs.lock().unwrap()[0].clone();
    out(b"old;");
    // 出力を流し続けながら付ける
    let writer = {
        let out = out.clone();
        std::thread::spawn(move || (0..2000).for_each(|_| out(b"x")))
    };
    let got = Arc::new(Mutex::new(Vec::<Vec<u8>>::new()));
    let g = got.clone();
    t.attach(
        &id,
        Arc::new(move |o: &Output| {
            if let Output::Data(d) = o {
                g.lock().unwrap().push(d.to_vec())
            }
            true
        }),
    );
    writer.join().unwrap();
    let got = got.lock().unwrap();
    assert!(got[0].starts_with(b"old;"), "最初に届くのは末尾");
    let total: usize = got.iter().map(Vec::len).sum();
    assert_eq!(total, 4 + 2000, "末尾と、付けた後の出力が、重なりも抜けもなく届く");
}

#[test]
fn a_listener_that_fails_is_removed() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let calls = Arc::new(Mutex::new(0));
    let c = calls.clone();
    t.attach(
        &id,
        Arc::new(move |_: &Output| {
            *c.lock().unwrap() += 1;
            false // 送り先のウィンドウが閉じた
        }),
    );
    let (out, _) = pty.outputs.lock().unwrap()[0].clone();
    out(b"a");
    out(b"b");
    assert_eq!(*calls.lock().unwrap(), 1, "1 度失敗したら外す");
}

#[test]
fn the_tail_is_bounded_and_a_cut_utf8_character_is_dropped_when_read() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let (out, _) = pty.outputs.lock().unwrap()[0].clone();
    let big = vec![b'x'; TAIL_BYTES + 10];
    out(&big);
    let tail = t.attach(&id, Arc::new(|_: &Output| true)).unwrap().tail;
    assert_eq!(tail.len(), TAIL_BYTES);

    // 「日本」（各 3 バイト）を文字の途中で 2 つの塊に割って送っても、末尾は元の文字列になる
    let text = "日本".as_bytes();
    out(&text[..4]);
    out(&text[4..]);
    assert!(t.read(&id, 6).unwrap().ends_with("日本"));
    assert_eq!(t.read(&id, 5).unwrap(), "本", "先頭が文字の途中なら、その端数は落とす");
    assert_eq!(decode_tail(&"あ".as_bytes()[1..]), "");
}

#[test]
fn status_is_sent_only_when_the_foreground_command_changes_and_close_hangs_up() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (a, _) = t.open("web/a", "p", &spec(), None).unwrap();
    t.open("web/a", "q", &spec(), None).unwrap();
    t.open("web/b", "p", &spec(), None).unwrap();
    let seen = Arc::new(Mutex::new(vec![]));
    let s = seen.clone();
    t.attach(
        &a,
        Arc::new(move |o: &Output| {
            if let Output::Status { foreground } = o {
                s.lock().unwrap().push(foreground.clone())
            }
            true
        }),
    );
    t.poll_status();
    *pty.front.lock().unwrap() = Some("sleep".into());
    t.poll_status();
    t.poll_status();
    assert_eq!(*seen.lock().unwrap(), [Some("sleep".to_string())], "変わったときだけ");
    let list = commands::run(&t, "terminal.list", json!({})).unwrap();
    assert_eq!(list[0]["foreground"], "sleep");
    assert_eq!(list[0]["busy"], true);

    let again = t.attach(&a, Arc::new(|_: &Output| true)).unwrap();
    assert_eq!(
        again.foreground.as_deref(),
        Some("sleep"),
        "付け直したときは今の前面のコマンドを返す（busy を失わない）"
    );

    commands::run(&t, "terminal.closeTask", json!({ "task": "web/a" })).unwrap();
    assert_eq!(*pty.hung.lock().unwrap(), [101, 102]);
    commands::run(&t, "terminal.close", json!({ "task": "web/b", "panel": "p" })).unwrap();
    assert_eq!(*pty.hung.lock().unwrap(), [101, 102, 103]);
    commands::run(&t, "terminal.close", json!({ "task": "web/b", "panel": "p" })).unwrap();
    assert!(commands::run(&t, "terminal.close", json!({ "task": "web/b" })).is_err());
    assert!(t.list().is_empty());
    assert_eq!(
        commands::run(&t, "terminal.open", json!({ "task": "x", "panel": "p", "cwd": "rel", "program": "/bin/sh" }))
            .unwrap_err()
            .code,
        asterism_kernel::error::ErrorCode::InvalidArgs
    );
}

#[test]
fn subagents_from_hooks_are_listed_with_the_terminal_and_announced_with_the_task() {
    let t = Terminals::new(Arc::new(FakePty::default()));
    let seen: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let s = seen.clone();
    t.observe_subagents(Arc::new(move |terminal: &str, task: &str| {
        s.lock().unwrap().push((terminal.into(), task.into()))
    }));
    let (id, _) = t.open("web/a", "p1", &spec(), None).unwrap();
    t.subagent_hook(&id, "Stop", &json!({})).unwrap();
    assert!(seen.lock().unwrap().is_empty(), "一覧が変わらなければ知らせない");
    assert!(t.list()[0].subagents.is_empty());
    t.subagent_hook(&id, "SubagentStart", &json!({ "agent_id": "a1", "agent_type": "Explore" })).unwrap();
    assert_eq!(*seen.lock().unwrap(), [(id.clone(), "web/a".to_string())]);
    assert_eq!(t.list()[0].subagents[0].kind, "Explore");
    assert!(t.subagent_hook("nope", "SubagentStart", &json!({ "agent_id": "a1" })).is_err());
    // SessionEnd が来ないままエージェントがいなくなっても、動作中のものを終わりにして知らせる
    t.report(&id, &crate::agent::Report::Prompt, None).unwrap();
    t.report(&id, &crate::agent::Report::End, None).unwrap();
    assert_eq!(t.list()[0].subagents[0].status, crate::subagents::SubagentStatus::Failed);
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[test]
fn the_context_of_agent_changes_carries_the_folder_the_shell_started_in() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let seen: Arc<Mutex<Vec<AgentChange>>> = Arc::default();
    let s = seen.clone();
    t.observe(Arc::new(move |c: &AgentChange| s.lock().unwrap().push(c.clone())));
    let open = |cwd: &str, context: Option<serde_json::Value>| {
        let mut a = json!({ "task": "web/a", "panel": "p", "cwd": cwd, "program": "/bin/sh" });
        if let Some(c) = context {
            a["context"] = c;
        }
        commands::run(&t, "terminal.open", a).unwrap()["id"].as_str().unwrap().to_string()
    };
    // 文脈を渡さない開き方（CLI）でも、フックはシェルの作業フォルダで動く
    let id = open("/w/web-app", None);
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    assert_eq!(seen.lock().unwrap()[0].context["cwd"], "/w/web-app");
    // ワークツリーに移した後に付け直しても、動いているシェルの作業フォルダのまま（文脈のほかの値は新しいもの）
    open("/w/worktrees/web-app", Some(json!({ "repoName": "web", "agent": "codex" })));
    t.report(&id, &crate::agent::Report::Prompt, None).unwrap();
    let c = seen.lock().unwrap()[1].context.clone();
    assert_eq!((c["cwd"].as_str(), c["agent"].as_str()), (Some("/w/web-app"), Some("codex")));
    // 文脈を渡さずに付け直しても（CLI）、覚えている文脈は消さない
    open("/w/web-app", None);
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    assert_eq!(seen.lock().unwrap()[2].context["repoName"], "web");
}

#[test]
fn reattaching_keeps_the_agent_the_terminal_was_launched_with_in_its_context() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let seen: Arc<Mutex<Vec<AgentChange>>> = Arc::default();
    let s = seen.clone();
    t.observe(Arc::new(move |c: &AgentChange| s.lock().unwrap().push(c.clone())));
    let open = |context: serde_json::Value| {
        let a = json!({ "task": "web/a", "panel": "agent-1", "cwd": "/w", "program": "/bin/sh", "context": context });
        commands::run(&t, "terminal.open", a).unwrap()["id"].as_str().unwrap().to_string()
    };
    // CLI の agent.launch で、タスクのエージェント（claude）と違う codex を起動した
    let id = open(json!({ "repoName": "web", "agent": "codex" }));
    // 付け直すタブは起動したプロファイルを知らず、タスクのエージェントを渡す。ほかの値は新しいものにする
    open(json!({ "repoName": "web-2", "agent": "claude" }));
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    let c = seen.lock().unwrap()[0].context.clone();
    assert_eq!((c["agent"].as_str(), c["repoName"].as_str()), (Some("codex"), Some("web-2")));
}

#[test]
fn agent_state_follows_terminal_signals_and_hook_reports() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let seen: Arc<Mutex<Vec<AgentChange>>> = Arc::default();
    let s = seen.clone();
    t.observe(Arc::new(move |c: &AgentChange| s.lock().unwrap().push(c.clone())));
    let (id, _) = t.open("web/a", "p1", &spec(), None).unwrap();
    assert!(
        pty.envs.lock().unwrap()[0].contains(&("ASTERISM_TERMINAL".into(), id.clone())),
        "フックがどのターミナルかを書ける"
    );
    let out = pty.outputs.lock().unwrap()[0].0.clone();
    out(b"\x1b]7501;state=working:app=codex\x1b\\");
    out(b"\x1b]7501;state=blocked:app=codex:kind=permission\x1b\\\x1b]9;Approval requested: ls\x07");
    let states = |v: &[AgentChange]| v.iter().map(|c| c.state.clone()).collect::<Vec<_>>();
    assert_eq!(
        states(&seen.lock().unwrap()),
        [Some(AgentState::Working), Some(AgentState::Waiting { message: Some("Approval requested: ls".into()) })]
    );
    assert_eq!(t.list()[0].agent, Some(AgentState::Waiting { message: Some("Approval requested: ls".into()) }));
    // フックからの報告（ターンの終わり）。前の状態も渡る
    commands::run(&t, "terminal.agentReport", json!({ "id": id, "event": "stop" })).unwrap();
    let last = seen.lock().unwrap().last().cloned().unwrap();
    assert_eq!((last.state, last.before.is_some(), last.task.as_str()), (Some(AgentState::Idle), true, "web/a"));
    assert!(commands::run(&t, "terminal.agentReport", json!({ "id": id, "event": "nope" })).is_err());
    // 前面がシェルに戻ったら、エージェントはいなくなる
    *pty.front.lock().unwrap() = Some("codex".into());
    t.poll_status();
    *pty.front.lock().unwrap() = None;
    t.poll_status();
    assert_eq!(seen.lock().unwrap().last().unwrap().state, None);
    assert_eq!(t.list()[0].agent, None);
}

/// 残した出力を覚えるだけの保存先。
#[derive(Default)]
struct MemoryStore(Mutex<std::collections::BTreeMap<(String, String), crate::saved::Saved>>);

impl crate::saved::SavedStore for MemoryStore {
    fn save(&self, task: &str, panel: &str, saved: &crate::saved::Saved) -> Result<(), String> {
        self.0.lock().unwrap().insert((task.into(), panel.into()), saved.clone());
        Ok(())
    }
    fn get(&self, task: &str, panel: &str) -> Option<crate::saved::Saved> {
        self.0.lock().unwrap().get(&(task.into(), panel.into())).cloned()
    }
    fn remove(&self, task: &str, panel: &str) {
        self.0.lock().unwrap().remove(&(task.to_string(), panel.to_string()));
    }
    fn remove_task(&self, task: &str) {
        self.0.lock().unwrap().retain(|(t, _), _| t != task);
    }
}

#[test]
fn closing_the_app_keeps_output_and_agent_and_the_next_open_takes_it_once() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let store = Arc::new(MemoryStore::default());
    t.set_store(store.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    pty.outputs.lock().unwrap()[0].0(b"hello\r\n");
    *pty.front.lock().unwrap() = Some("claude".into());
    t.set_agent_session(&id, crate::saved::AgentSession { agent: "claude".into(), id: Some("s1".into()) }).unwrap();
    t.close_all();
    let saved = t.saved("web/a", "p").unwrap();
    assert_eq!(saved.text, "hello\r\n");
    assert_eq!(saved.agent.unwrap().id.as_deref(), Some("s1"));

    let out =
        commands::run(&t, "terminal.open", json!({ "task": "web/a", "panel": "p", "cwd": "/w", "program": "/bin/sh" }))
            .unwrap();
    assert_eq!(out["resumable"]["agent"]["id"], "s1");
    let id2 = out["id"].as_str().unwrap().to_string();
    assert!(t.read(&id2, 4096).unwrap().starts_with("hello\r\n"), "残した出力が先頭にある（付け直しても見える）");
    assert!(t.saved("web/a", "p").is_none(), "受け取ったら消す");
    let again =
        commands::run(&t, "terminal.open", json!({ "task": "web/a", "panel": "p", "cwd": "/w", "program": "/bin/sh" }))
            .unwrap();
    assert_eq!(again["created"], false);
    assert_eq!(again["resumable"]["agent"]["id"], "s1", "付け直しても、閉じるまでは出す");
    commands::run(&t, "terminal.clearResumable", json!({ "id": id2 })).unwrap();
    assert!(t.resumable(&id2).is_none());
}

#[test]
fn a_closed_terminal_is_not_revived_by_late_output_and_an_exit_clears_the_agent() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let changes = Arc::new(Mutex::new(Vec::new()));
    let seen = changes.clone();
    t.observe(Arc::new(move |c: &crate::agent::AgentChange| seen.lock().unwrap().push(c.state.clone())));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let (id2, _) = t.open("web/a", "q", &spec(), None).unwrap();
    pty.outputs.lock().unwrap()[0].0("\x1b]0;◐ x\x07".as_bytes());
    t.close(&id).unwrap();
    pty.outputs.lock().unwrap()[0].0("\x1b]0;✳ x\x07".as_bytes());
    assert_eq!(*changes.lock().unwrap(), [Some(crate::agent::AgentState::Working), None], "閉じた後の合図は読まない");

    pty.outputs.lock().unwrap()[1].0("\x1b]0;◐ x\x07".as_bytes());
    pty.outputs.lock().unwrap()[1].1();
    assert!(t.list().iter().find(|i| i.id == id2).unwrap().agent.is_none(), "シェルが終わったら状態を消す");
}

#[test]
fn a_failed_start_keeps_the_saved_output_for_the_next_try() {
    struct Broken;
    impl Pty for Broken {
        fn spawn(&self, _: &SpawnSpec, _: OutputFn, _: ExitFn) -> Result<Box<dyn PtyProcess>, String> {
            Err("no shell".into())
        }
    }
    let t = Terminals::new(Arc::new(Broken));
    let store = Arc::new(MemoryStore::default());
    t.set_store(store.clone());
    crate::saved::SavedStore::save(
        &*store,
        "web/a",
        "p",
        &crate::saved::Saved { text: "kept".into(), agent: None, hibernated: false },
    )
    .unwrap();
    assert!(t.open("web/a", "p", &spec(), None).is_err());
    assert_eq!(t.saved("web/a", "p").map(|s| s.text), Some("kept".into()), "起動に失敗したら、残した出力は消さない");

    // シェルは起動できたが、再開のコマンドを書けなかった（すぐ終わったなど）
    struct Mute;
    impl PtyProcess for Mute {
        fn pid(&self) -> Option<u32> {
            None
        }
        fn write(&mut self, _: &[u8]) -> Result<(), String> {
            Err("closed".into())
        }
        fn resize(&mut self, _: u16, _: u16) -> Result<(), String> {
            Ok(())
        }
        fn foreground(&self) -> Option<String> {
            None
        }
        fn hangup(&mut self) {}
    }
    struct Quits;
    impl Pty for Quits {
        fn spawn(&self, _: &SpawnSpec, _: OutputFn, _: ExitFn) -> Result<Box<dyn PtyProcess>, String> {
            Ok(Box::new(Mute))
        }
    }
    let t = Terminals::new(Arc::new(Quits));
    t.set_store(store.clone());
    assert!(t.open("web/a", "p", &spec(), Some("claude --resume s1")).is_err());
    assert_eq!(t.saved("web/a", "p").map(|s| s.text), Some("kept".into()), "再開のコマンドを書けなければ消さない");
}

#[test]
fn only_idle_agents_with_a_known_session_in_the_foreground_are_hibernated() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    t.set_store(Arc::new(MemoryStore::default()));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let zero = std::time::Duration::ZERO;
    *pty.front.lock().unwrap() = Some("claude".into());
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    assert!(t.hibernate_idle(zero).is_empty(), "セッションが分からなければ止めない");
    t.set_agent_session(&id, crate::saved::AgentSession { agent: "claude".into(), id: Some("s1".into()) }).unwrap();
    *pty.front.lock().unwrap() = Some("vim".into());
    assert!(t.hibernate_idle(zero).is_empty(), "前面がほかのコマンドなら止めない");
    *pty.front.lock().unwrap() = Some("claude".into());
    assert!(t.hibernate_idle(std::time::Duration::from_secs(3600)).is_empty(), "まだ時間がたっていない");
    assert_eq!(t.hibernate_idle(zero), std::slice::from_ref(&id));
    assert!(t.saved("web/a", "p").unwrap().hibernated);
    assert_eq!(*pty.hung.lock().unwrap(), [101]);
}

#[test]
fn an_idle_codex_whose_session_the_hook_told_is_hibernated_like_claude() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    t.set_store(Arc::new(MemoryStore::default()));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    *pty.front.lock().unwrap() = Some("codex".into());
    // Codex の入力待ちはフックではなく端末の合図（OSC 7501）で分かる
    let out = pty.outputs.lock().unwrap()[0].0.clone();
    out(b"\x1b]7501;state=working:app=codex\x1b\\\x1b]7501;state=idle:app=codex\x1b\\");
    let zero = std::time::Duration::ZERO;
    assert!(t.hibernate_idle(zero).is_empty(), "セッションが分からなければ止めない");
    let codex = crate::saved::AgentSession { agent: "codex".into(), id: Some("019a-1".into()) };
    t.set_agent_session(&id, codex.clone()).unwrap();
    assert_eq!(t.hibernate_idle(zero), std::slice::from_ref(&id));
    assert_eq!(t.saved("web/a", "p").unwrap().agent, Some(codex), "codex resume <ID> で戻す");
}

#[test]
fn a_saved_agent_without_a_session_id_from_an_older_version_still_reads() {
    let old: crate::saved::Saved =
        serde_json::from_value(json!({ "text": "x", "agent": { "agent": "codex" } })).unwrap();
    assert_eq!(old.agent, Some(crate::saved::AgentSession { agent: "codex".into(), id: None }));
    assert!(!old.hibernated);
}

#[test]
fn an_idle_agent_with_a_running_subagent_is_not_hibernated() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    t.set_store(Arc::new(MemoryStore::default()));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    *pty.front.lock().unwrap() = Some("claude".into());
    t.set_agent_session(&id, crate::saved::AgentSession { agent: "claude".into(), id: Some("s1".into()) }).unwrap();
    // 裏で動かすサブエージェント（親のターンが終わっても動き続ける）
    let call = json!({ "tool_name": "Agent", "tool_use_id": "c1", "tool_input": { "description": "d", "run_in_background": true } });
    t.subagent_hook(&id, "PreToolUse", &call).unwrap();
    t.subagent_hook(&id, "SubagentStart", &json!({ "agent_id": "a1", "agent_type": "general-purpose" })).unwrap();
    t.subagent_hook(&id, "Stop", &json!({})).unwrap();
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    let ms = std::time::Duration::from_millis;
    assert!(t.hibernate_idle(ms(0)).is_empty(), "子が作業中なら、親が入力待ちでも止めない");
    std::thread::sleep(ms(300));
    t.subagent_hook(&id, "SubagentStop", &json!({ "agent_id": "a1" })).unwrap();
    assert!(t.hibernate_idle(ms(200)).is_empty(), "子が終わったら数え直す（親が子の結果を受け取る前に止めない）");
    assert_eq!(t.hibernate_idle(ms(0)), std::slice::from_ref(&id));
}

#[test]
fn an_agent_whose_output_cannot_be_saved_is_not_hibernated() {
    struct Full;
    impl crate::saved::SavedStore for Full {
        fn save(&self, _: &str, _: &str, _: &crate::saved::Saved) -> Result<(), String> {
            Err("disk full".into())
        }
        fn get(&self, _: &str, _: &str) -> Option<crate::saved::Saved> {
            None
        }
        fn remove(&self, _: &str, _: &str) {}
        fn remove_task(&self, _: &str) {}
    }
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    t.set_store(Arc::new(Full));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    *pty.front.lock().unwrap() = Some("claude".into());
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    t.set_agent_session(&id, crate::saved::AgentSession { agent: "claude".into(), id: Some("s1".into()) }).unwrap();
    assert!(t.hibernate_idle(std::time::Duration::ZERO).is_empty());
    assert!(pty.hung.lock().unwrap().is_empty(), "残せないなら止めない");
}

#[test]
fn wait_output_sees_only_new_output_and_returns_on_pattern_idle_or_timeout() {
    let pty = Arc::new(FakePty::default());
    let t = Arc::new(Terminals::new(pty.clone()));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let out = pty.outputs.lock().unwrap()[0].0.clone();
    out(b"DONE before\r\n");
    let ms = std::time::Duration::from_millis;
    let waited = t.wait_output(&id, Some("DONE"), None, ms(200)).unwrap();
    assert_eq!(waited.reason, crate::terminals::WaitReason::Timeout, "呼ぶ前の出力では返らない");
    let (t2, id2) = (t.clone(), id.clone());
    let h = std::thread::spawn(move || t2.wait_output(&id2, Some("DONE"), None, ms(3000)).unwrap());
    std::thread::sleep(ms(150));
    out(b"step 1\r\nDONE\r\n");
    let w = h.join().unwrap();
    assert_eq!(w.reason, crate::terminals::WaitReason::Pattern);
    assert!(w.output.contains("step 1") && !w.output.contains("before"));
    assert_eq!(t.wait_output(&id, None, Some(ms(150)), ms(3000)).unwrap().reason, crate::terminals::WaitReason::Idle);
    // 止まった期限（190ms）より先にタイムアウト（150ms）が来る。見に行く 200ms の時点で両方過ぎていてもタイムアウト
    assert_eq!(t.wait_output(&id, None, Some(ms(190)), ms(150)).unwrap().reason, crate::terminals::WaitReason::Timeout);
}

#[test]
fn agent_wait_counts_turns_so_a_send_does_not_look_done_and_reports_waiting_and_end() {
    let pty = Arc::new(FakePty::default());
    let t = Arc::new(Terminals::new(pty.clone()));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let ms = std::time::Duration::from_millis;
    use crate::{agent::Report, terminals::AgentOutcome};
    assert_eq!(
        t.wait_agent(&id, 0, ms(200)).unwrap().outcome,
        AgentOutcome::Timeout,
        "起動した直後の空の状態は終わりではない"
    );
    // 最初の指示に取りかかる前の入力待ち（題名の ✳ など）は、ターンの終わりではない
    t.report(&id, &Report::Stop, None).unwrap();
    assert_eq!(t.wait_agent(&id, 0, ms(200)).unwrap().outcome, AgentOutcome::Timeout);
    t.report(&id, &Report::Prompt, None).unwrap();
    t.report(&id, &Report::Stop, None).unwrap();
    let refused = commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "rm -rf x" })).unwrap_err();
    assert!(refused.message.contains("シェルに戻っています"), "エージェントがいないシェルには打ち込まない");
    assert!(!pty.written.lock().unwrap().iter().any(|w| w.contains("rm -rf x")));
    *pty.front.lock().unwrap() = Some("claude".into());
    hooked(&t, &id, "claude");
    let sent = commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "next" })).unwrap();
    assert_eq!(sent["turn"], 1);
    assert!(pty.written.lock().unwrap().iter().any(|w| w.contains("\u{1b}[200~next\u{1b}[201~")));
    assert_eq!(
        t.wait_agent(&id, 1, ms(200)).unwrap().outcome,
        AgentOutcome::Timeout,
        "送った直後の入力待ちは前のターン"
    );
    t.report(&id, &Report::Prompt, None).unwrap();
    t.report(&id, &Report::Permission, Some("Bash: ls".into())).unwrap();
    assert_eq!(
        t.wait_agent(&id, 1, ms(200)).unwrap().outcome,
        AgentOutcome::Waiting { message: Some("Bash: ls".into()) }
    );
    t.report(&id, &Report::Prompt, None).unwrap();
    t.report(&id, &Report::Stop, None).unwrap();
    let w = commands::run(&t, "agent.wait", json!({ "terminal": id, "afterTurn": 1, "timeoutMs": 200 })).unwrap();
    assert_eq!((w["outcome"].as_str(), w["turn"].as_u64()), (Some("done"), Some(2)));
    t.report(&id, &Report::End, None).unwrap();
    assert_eq!(t.wait_agent(&id, 2, ms(200)).unwrap().outcome, AgentOutcome::Ended);
    // 作業中に落ちてから起動し直した直後の入力待ちも、ターンに数えない
    t.report(&id, &Report::Prompt, None).unwrap();
    t.report(&id, &Report::End, None).unwrap();
    t.report(&id, &Report::Stop, None).unwrap();
    assert_eq!(t.turns(&id).unwrap(), 2);
}

#[test]
fn a_listener_attached_after_the_shell_ended_is_told_it_ended() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    pty.outputs.lock().unwrap()[0].1();
    let exits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = exits.clone();
    let listener: crate::terminals::Listener = Arc::new(move |o: &Output| {
        if matches!(o, Output::Exit) {
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        true
    });
    t.attach(&id, listener).unwrap();
    assert_eq!(exits.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn a_shell_that_ends_while_the_agent_works_is_reported_as_ended_not_timeout() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    t.report(&id, &crate::agent::Report::Prompt, None).unwrap();
    pty.outputs.lock().unwrap()[0].1();
    let w = t.wait_agent(&id, 0, std::time::Duration::from_secs(5)).unwrap();
    assert_eq!(w.outcome, crate::terminals::AgentOutcome::Ended);
}

#[test]
fn closing_again_without_resuming_keeps_the_restored_session() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let store = Arc::new(MemoryStore::default());
    t.set_store(store.clone());
    let session = crate::saved::AgentSession { agent: "claude".into(), id: Some("s1".into()) };
    crate::saved::SavedStore::save(
        &*store,
        "web/a",
        "p",
        &crate::saved::Saved { text: "x".into(), agent: Some(session.clone()), hibernated: true },
    )
    .unwrap();
    t.open("web/a", "p", &spec(), None).unwrap();
    // 「再開」を押さずに、もう一度アプリを閉じる
    t.close_all();
    assert_eq!(t.saved("web/a", "p").and_then(|s| s.agent), Some(session), "次に開いたときも再開できる");
}

#[test]
fn a_stuck_write_does_not_block_other_terminals() {
    // 書き込みが 2 秒詰まるターミナル
    struct Slow;
    impl PtyProcess for Slow {
        fn pid(&self) -> Option<u32> {
            None
        }
        fn write(&mut self, _: &[u8]) -> Result<(), String> {
            Ok(())
        }
        fn input(&self) -> Option<crate::pty::InputFn> {
            Some(Arc::new(|_: &[u8]| {
                std::thread::sleep(std::time::Duration::from_secs(2));
                Ok(())
            }))
        }
        fn resize(&mut self, _: u16, _: u16) -> Result<(), String> {
            Ok(())
        }
        fn foreground(&self) -> Option<String> {
            None
        }
        fn hangup(&mut self) {}
    }
    struct SlowPty;
    impl Pty for SlowPty {
        fn spawn(&self, _: &SpawnSpec, _: OutputFn, _: ExitFn) -> Result<Box<dyn PtyProcess>, String> {
            Ok(Box::new(Slow))
        }
    }
    let t = Arc::new(Terminals::new(Arc::new(SlowPty)));
    let (a, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let (b, _) = t.open("web/b", "p", &spec(), None).unwrap();
    let (t2, a2) = (t.clone(), a.clone());
    let stuck = std::thread::spawn(move || t2.write(&a2, b"x"));
    std::thread::sleep(std::time::Duration::from_millis(100));
    let start = std::time::Instant::now();
    t.resize(&b, 80, 24).unwrap();
    t.close(&b).unwrap();
    assert!(start.elapsed() < std::time::Duration::from_secs(1), "ほかのターミナルの操作が書き込みを待っている");
    stuck.join().unwrap().unwrap();
}

#[test]
fn a_pattern_pushed_out_of_the_tail_by_a_flood_is_still_seen() {
    let pty = Arc::new(FakePty::default());
    let t = Arc::new(Terminals::new(pty.clone()));
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let out = pty.outputs.lock().unwrap()[0].0.clone();
    let (t2, id2) = (t.clone(), id.clone());
    let h = std::thread::spawn(move || {
        t2.wait_output(&id2, Some("DONE"), None, std::time::Duration::from_secs(3)).unwrap()
    });
    std::thread::sleep(std::time::Duration::from_millis(50));
    // 文字の直後に、末尾に残す量より多い出力が、見に行く前に続けて来る（境目もまたぐ）
    out(b"build DO");
    out(b"NE\r\n");
    out(&vec![b'x'; TAIL_BYTES + 1024]);
    assert_eq!(h.join().unwrap().reason, crate::terminals::WaitReason::Pattern);
}

#[test]
fn agent_prompt_writes_only_while_the_agent_is_in_front() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    hooked(&t, &id, "codex");
    let prompt = |text: &str| commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": text }));
    // エージェントが終わった後に開いたエディタやシェルには打ち込まない（Enter 付きで、中身がコマンドとして実行される）
    for front in ["vim", "bash", "node"] {
        *pty.front.lock().unwrap() = Some(front.into());
        let refused = prompt("rm -rf x").unwrap_err();
        assert!(refused.message.contains(front), "{}", refused.message);
    }
    assert!(pty.written.lock().unwrap().is_empty(), "断ったら何も書かない");
    *pty.front.lock().unwrap() = Some("codex".into());
    prompt("ok").unwrap();
    // 貼り付けた後にエージェントが終わったら、Enter は送らない（貼り付けた文がシェルの行に残っても実行させない）
    pty.written.lock().unwrap().clear();
    *pty.front.lock().unwrap() = Some("claude".into());
    *pty.front_after_write.lock().unwrap() = Some(None);
    let refused = prompt("ls").unwrap_err();
    assert!(refused.message.contains("Enter"), "{}", refused.message);
    assert_eq!(pty.written.lock().unwrap().as_slice(), ["\u{1b}[200~ls\u{1b}[201~"]);
}

#[test]
fn agent_prompt_accepts_the_launched_agent_and_drops_control_characters() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let opened = commands::run(
        &t,
        "terminal.open",
        json!({ "task": "web/a", "panel": "p", "cwd": "/w", "program": "/bin/zsh", "run": "gemini x", "agent": "gemini" }),
    )
    .unwrap();
    let id = opened["id"].as_str().unwrap();
    pty.written.lock().unwrap().clear();
    // claude・codex のほかのプロファイルも、起動したエージェントが前面で、承認待ちが分かれば送れる
    *pty.front.lock().unwrap() = Some("gemini".into());
    hooked(&t, id, "gemini");
    // 差分の行に貼り付けの終わりの合図があっても、残りを端末の入力にしない（改行とタブは残す）
    commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "a\n\tb\u{1b}[201~rm -rf ~\r" })).unwrap();
    assert_eq!(pty.written.lock().unwrap().as_slice(), ["\u{1b}[200~a\n\tb[201~rm -rf ~\u{1b}[201~", "\r"]);
}

#[test]
fn agent_prompt_learns_the_first_program_in_front_of_a_launched_agent_and_forgets_it_when_it_leaves() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let opened = commands::run(
        &t,
        "terminal.open",
        json!({ "task": "web/a", "panel": "p", "cwd": "/w", "program": "/bin/zsh", "run": "my-agent", "agent": "my-agent" }),
    )
    .unwrap();
    let id = opened["id"].as_str().unwrap();
    let front = |f: Option<&str>| *pty.front.lock().unwrap() = f.map(String::from);
    hooked(&t, id, "my-agent");
    let prompt = |text: &str| commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": text }));
    // fork から exec までのあいだはシェルの名前が見える。覚えない
    front(Some("zsh"));
    assert!(prompt("x").is_err());
    // npm で入れた CLI は前面が node になる
    front(Some("node"));
    t.poll_status();
    prompt("ok").unwrap();
    // エージェントが終わってシェルに戻ったら忘れる。後から起動した node の REPL・vim は覚え直さない
    front(None);
    t.poll_status();
    for f in ["node", "vim", "node"] {
        front(Some(f));
        assert!(prompt("rm -rf x").is_err(), "{f}");
    }
    // シェルに戻ったのを見ないまま別のものが前面に出ても忘れる
    let (b, _) = t.open("web/a", "q", &spec(), None).unwrap();
    t.set_launched_agent(&b, "my-agent".into()).unwrap();
    hooked(&t, &b, "my-agent");
    front(Some("node"));
    commands::run(&t, "agent.prompt", json!({ "terminal": b, "text": "ok" })).unwrap();
    front(Some("vim"));
    assert!(commands::run(&t, "agent.prompt", json!({ "terminal": b, "text": "x" })).is_err());
    front(Some("node"));
    assert!(commands::run(&t, "agent.prompt", json!({ "terminal": b, "text": "x" })).is_err());
    // エージェントを起動し直した（TUI が状態を知らせた）と分かったら、そのとき前面のものを覚え直す
    t.report(id, &crate::agent::Report::Stop, None).unwrap();
    prompt("again").unwrap();
    assert!(!pty.written.lock().unwrap().iter().any(|w| w.contains("rm -rf x")));
}

#[test]
fn agent_prompt_forgets_the_launched_agent_once_its_process_leaves_even_if_one_of_the_same_name_follows() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let open = |panel: &str| {
        let a = json!({ "task": "web/a", "panel": panel, "cwd": "/w", "program": "/bin/zsh", "run": "node agent.js", "agent": "node" });
        commands::run(&t, "terminal.open", a).unwrap()["id"].as_str().unwrap().to_string()
    };
    let front = |f: Option<&str>, g: Option<u32>| {
        *pty.front.lock().unwrap() = f.map(String::from);
        *pty.group.lock().unwrap() = g;
    };
    let prompt = |id: &str| commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "rm -rf x" }));
    // node agent.js で起動したエージェント（グループ 7）には送れる
    let id = open("p");
    front(Some("node"), Some(7));
    hooked(&t, &id, "node");
    prompt(&id).unwrap();
    // 終わり、前面の見回り（poll_status）より先に同じタブで node の REPL（グループ 8）を開いた。遅れたフックで承認待ちが分かっても送らない
    front(Some("node"), Some(8));
    hooked(&t, &id, "node");
    let refused = prompt(&id).unwrap_err();
    assert!(refused.message.contains("前面で node が実行中です"), "{}", refused.message);
    // グループの番号が分からない PTY でも、シェルに戻ったのを見たら忘れる
    let id = open("q");
    front(Some("node"), None);
    hooked(&t, &id, "node");
    prompt(&id).unwrap();
    front(None, None);
    t.poll_status();
    front(Some("node"), None);
    hooked(&t, &id, "node");
    assert!(prompt(&id).is_err());
    assert_eq!(pty.written.lock().unwrap().iter().filter(|w| w.contains("rm -rf x")).count(), 2, "送れたのは 2 回だけ");
}

#[test]
fn a_launched_agent_that_never_came_to_the_front_is_not_replaced_by_what_the_user_starts_next() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), Some("my-agent")).unwrap();
    t.set_launched_agent(&id, "my-agent".into()).unwrap();
    // rc を読んでいる間（行エディタはまだ待っていない）は、起動を待ち続ける
    t.poll_status();
    // プロンプトが起動のコマンドを読む前の一瞬を見ても、起動を待ち続ける
    pty.ready.store(true, std::sync::atomic::Ordering::SeqCst);
    t.poll_status();
    *pty.front.lock().unwrap() = Some("node".into());
    hooked(&t, &id, "my-agent");
    commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "ok" })).unwrap();
    pty.written.lock().unwrap().clear();

    let (id, _) = t.open("web/a", "q", &spec(), Some("my-agent")).unwrap();
    t.set_launched_agent(&id, "my-agent".into()).unwrap();
    let prompt = || commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "x" }));
    // 起動できずに（または poll より短く）終わり、シェルがプロンプトで待ち続ける。その後に利用者が起動した vim は覚えない
    *pty.front.lock().unwrap() = None;
    t.poll_status();
    std::thread::sleep(std::time::Duration::from_millis(600));
    t.poll_status();
    *pty.front.lock().unwrap() = Some("vim".into());
    t.poll_status();
    assert!(prompt().is_err());
    // 起動したものと同じ名前のもの（node agent.js が落ちた後の node の REPL など）を後から開き、遅れたフックが届いても送らない
    *pty.front.lock().unwrap() = Some("my-agent".into());
    hooked(&t, &id, "my-agent");
    assert!(prompt().is_err());
    assert!(pty.written.lock().unwrap().iter().all(|w| w == "my-agent\r"), "起動のコマンドのほかは何も書かない");
}

#[test]
fn agent_prompt_is_refused_while_the_agent_waits_for_approval() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    *pty.front.lock().unwrap() = Some("claude".into());
    t.report(&id, &crate::agent::Report::Permission, Some("Bash: rm".into())).unwrap();
    // 貼り付けて Enter を送ると、承認の画面で選んでいる答えで答えてしまう
    let refused = commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "next" })).unwrap_err();
    assert!(refused.message.contains("承認待ち"), "{}", refused.message);
    assert!(pty.written.lock().unwrap().is_empty());
    t.report(&id, &crate::agent::Report::Prompt, None).unwrap();
    commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "next" })).unwrap();
}

#[test]
fn agent_prompt_reaches_an_agent_restarted_in_a_terminal_opened_without_launching_one() {
    // アプリを開き直したターミナルは起動のコマンドなしで開き、「再開」は動いているシェルに起動の行を書くだけ
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let front = |f: Option<&str>| *pty.front.lock().unwrap() = f.map(String::from);
    let prompt = || commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "x" }));
    // エージェントだと分かる前の node の REPL・vim は覚えない
    for f in ["node", "vim"] {
        front(Some(f));
        t.poll_status();
        assert!(prompt().is_err(), "{f}");
    }
    front(None);
    t.poll_status();
    // 「再開」で起動したエージェント（npm の CLI は前面が node）が状態を知らせ始めたら、そのとき前面のものを覚える
    t.write(&id, b"claude --resume s\r").unwrap();
    front(Some("node"));
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    prompt().unwrap();
    // 終わってシェルに戻ったら忘れる。後から起動した vim・node は覚え直さない
    front(None);
    t.poll_status();
    for f in ["vim", "node"] {
        front(Some(f));
        assert!(prompt().is_err(), "{f}");
    }
}

#[test]
fn agent_prompt_is_refused_when_nothing_can_tell_whether_the_agent_waits_for_approval() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    let out = pty.outputs.lock().unwrap()[0].0.clone();
    let prompt = || commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "x" }));
    // 手で起動した claude（フック無し）。題名の印では承認待ちが分からない（確認を出している間も ✳）
    *pty.front.lock().unwrap() = Some("claude".into());
    t.poll_status();
    out("\x1b]0;✳ claude\x07".as_bytes());
    let refused = prompt().unwrap_err();
    assert!(refused.message.contains("承認待ちかどうかを確認できない"), "{}", refused.message);
    assert!(pty.written.lock().unwrap().is_empty(), "承認の画面に貼り付けと Enter を届けない");
    // Codex が自分から送る OSC 7501 を見たら、承認待ちが分かる
    out(b"\x1b]7501;state=idle:app=codex\x1b\\");
    prompt().unwrap();
    // エージェントが終わってシェルに戻ったら、次に手で起動したものの分は分からない
    *pty.front.lock().unwrap() = None;
    t.poll_status();
    *pty.front.lock().unwrap() = Some("claude".into());
    assert!(prompt().unwrap_err().message.contains("確認できない"));
    // フック（Asterism が付けて起動した Claude Code）が届けば分かる。最初の発言の前でも SessionStart で届く
    hooked(&t, &id, "claude");
    prompt().unwrap();
    // 終わってシェルに戻るのを見た後に、SessionEnd のフック（セッション ID 付き）が遅れて届いても、次に手で起動した claude には送らない
    *pty.front.lock().unwrap() = None;
    t.poll_status();
    hooked(&t, &id, "claude");
    t.report(&id, &crate::agent::Report::End, None).unwrap();
    t.poll_status();
    *pty.front.lock().unwrap() = Some("claude".into());
    assert!(prompt().unwrap_err().message.contains("確認できない"));
}

#[test]
fn agent_prompt_is_refused_while_the_screen_shows_an_approval_prompt_but_a_pasted_note_quoting_one_is_sent() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (id, _) = t.open("web/a", "p", &spec(), None).unwrap();
    *pty.front.lock().unwrap() = Some("claude".into());
    t.report(&id, &crate::agent::Report::Stop, None).unwrap();
    let dialog = "Bash command\n  rm -rf build\nDo you want to proceed?\n❯ 1. Yes\n  2. No, and tell Claude what to do differently (esc)\n";
    // フックが承認待ちを知らせる前（取りこぼし）でも、画面に承認の画面が出ていれば送らない
    *pty.screen.lock().unwrap() = Some(dialog.into());
    let refused = commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": "x" })).unwrap_err();
    assert!(refused.message.contains("承認の画面"), "{}", refused.message);
    assert!(pty.written.lock().unwrap().is_empty());
    // 貼り付けた文が承認の画面の文を引用していても、Enter は送る（貼り付けた後の画面には自分の文が出ている）
    *pty.screen.lock().unwrap() = Some("> ".into());
    commands::run(&t, "agent.prompt", json!({ "terminal": id, "text": dialog })).unwrap();
    assert_eq!(pty.written.lock().unwrap().last().map(String::as_str), Some("\r"));
}

#[test]
fn agent_targets_lists_the_tasks_agent_terminals_with_the_reason_each_cannot_be_sent_to() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    let (a, _) = t.open("web/a", "agent-1", &spec(), None).unwrap();
    t.set_launched_agent(&a, "claude".into()).unwrap();
    // エージェントを起動していないシェルと、別のタスクのターミナルは並べない
    t.open("web/a", "terminal", &spec(), None).unwrap();
    let (other, _) = t.open("web/b", "agent-1", &spec(), None).unwrap();
    t.set_launched_agent(&other, "claude".into()).unwrap();
    let targets = || commands::run(&t, "agent.targets", json!({ "task": "web/a" })).unwrap();
    let got = targets();
    assert_eq!(got.as_array().unwrap().len(), 1, "{got}");
    assert_eq!((got[0]["terminal"].as_str(), got[0]["agent"].as_str()), (Some(a.as_str()), Some("claude")));
    assert!(got[0]["reason"].as_str().unwrap().contains("シェルに戻っています"), "{got}");
    assert!(!got[0]["reason"].as_str().unwrap().contains(a.as_str()), "メニューの欄に内部の ID を出さない: {got}");
    *pty.front.lock().unwrap() = Some("claude".into());
    assert!(targets()[0]["reason"].as_str().unwrap().contains("確認できない"));
    t.report(&a, &crate::agent::Report::Stop, None).unwrap();
    assert_eq!(targets()[0]["reason"], serde_json::Value::Null, "送れる");
    t.report(&a, &crate::agent::Report::Permission, None).unwrap();
    assert!(targets()[0]["reason"].as_str().unwrap().contains("承認待ち"));
}

#[test]
fn agent_targets_are_listed_in_the_order_the_terminals_were_opened() {
    let pty = Arc::new(FakePty::default());
    let t = Terminals::new(pty.clone());
    // 文字列の順だと t10 が t2 より前に来る
    let ids: Vec<String> = (1..=10)
        .map(|n| {
            let (id, _) = t.open("web/a", &format!("agent-{n}"), &spec(), None).unwrap();
            t.set_launched_agent(&id, "claude".into()).unwrap();
            id
        })
        .collect();
    let got: Vec<String> = t.prompt_targets("web/a").into_iter().map(|p| p.terminal).collect();
    assert_eq!(got, ids);
}
