//! core を組み立てて、コマンド → 責務の crate → イベント → 購読者 の流れを通す。

use std::sync::{Arc, Mutex};

use asterism_core::core::Core;
use asterism_kernel::{
    command::CommandSpec,
    error::ErrorCode,
    event::{Cleanup, Event},
    id::TaskId,
};
use serde_json::json;

#[test]
fn task_commands_reach_subscribers_as_events() {
    let core = Core::new();
    let seen = Arc::new(Mutex::new(vec![]));
    let s = seen.clone();
    core.subscribe(Arc::new(move |e: &Event| s.lock().unwrap().push(e.clone())));

    core.run("project.add", json!({"root": "/w/web-app"})).unwrap();
    core.run("task.add", json!({"project": "web-app", "title": "Fix login"})).unwrap();
    core.run("task.markDone", json!({"task": "web-app/fix-login"})).unwrap();

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0], Event::ProjectsChanged);
    assert_eq!(seen[2], Event::TaskMarkedDone { task: TaskId("web-app/fix-login".into()), cleanup: Cleanup::None });
}

#[test]
fn attaching_a_worktree_tells_subscribers_which_tasks_moved() {
    // CLI で関連付け直しても、画面（情報の欄・ソース管理）が読み直せるように
    let core = Core::new();
    let seen = Arc::new(Mutex::new(vec![]));
    let s = seen.clone();
    core.subscribe(Arc::new(move |e: &Event| s.lock().unwrap().push(e.clone())));
    let attach = |task: &str, branch: &str| {
        core.run("worktree.attach", json!({"task": task, "repoRoot": "/r", "path": "/w/a", "branch": branch})).unwrap();
    };
    attach("web-app/a", "asterism/a");
    // 同じ場所を別のタスクが関連付けると、前のタスクの記録は外れる
    attach("web-app/b", "asterism/b");

    let changed = |t: &str| Event::WorktreeChanged { task: TaskId(t.into()) };
    assert_eq!(*seen.lock().unwrap(), [changed("web-app/a"), changed("web-app/a"), changed("web-app/b")]);
}

#[test]
fn outside_registrations_use_the_same_form_and_can_call_back_into_core() {
    let core = Arc::new(Core::new());
    let inner = core.clone();
    let spec = CommandSpec {
        id: "ui.countTasks".into(),
        title: "数える".into(),
        args: json!({"type": "object"}),
        when: Some("windowFocus".into()),
        hidden: false,
    };
    // 外から登録した処理が、core のコマンドを呼び返しても固まらない
    core.register(
        spec,
        Arc::new(move |_| {
            let list = inner.run("task.list", json!({}))?;
            Ok(json!(list.as_array().map_or(0, Vec::len)))
        }),
    )
    .unwrap();
    assert!(core.specs().iter().any(|s| s.id == "ui.countTasks"));
    assert!(!core.enabled("ui.countTasks", &Default::default()));
    let ctx = json!({"windowFocus": true}).as_object().unwrap().clone();
    assert!(core.enabled("ui.countTasks", &ctx));
    assert_eq!(core.run("ui.countTasks", json!({})).unwrap(), json!(0));
    assert_eq!(core.run("ui.nope", json!({})).unwrap_err().code, ErrorCode::NotFound);
    assert!(core.unregister("ui.countTasks"));
}

#[test]
fn an_opened_core_keeps_order_and_done_across_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    let seed = json!({"tasks": [
        {"id": "web-app/a", "project": "web-app", "title": "a"},
        {"id": "web-app/b", "project": "web-app", "title": "b"},
    ]});
    {
        let core = Core::open(&path).unwrap();
        core.run("task.seed", seed.clone()).unwrap();
        core.run("task.move", json!({"task": "web-app/b", "to": "web-app/a"})).unwrap();
        core.run("task.markDone", json!({"task": "web-app/a"})).unwrap();
    }
    let before = Core::open(&path).unwrap().run("task.list", json!({})).unwrap();
    let again = Core::open(&path).unwrap();
    // 起動のたびに画面が同じ seed を流しても、並びと対応済みは変わらない
    again.run("task.seed", seed).unwrap();
    let after = again.run("task.list", json!({})).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        after,
        json!([
            {"id": "web-app/b", "project": "web-app", "title": "b", "done": false},
            {"id": "web-app/a", "project": "web-app", "title": "a", "done": true},
        ])
    );
}

#[test]
fn the_session_log_survives_restarts_next_to_the_task_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    {
        let core = Core::open(&path).unwrap();
        core.run("task.seed", json!({"tasks": [{"id": "web-app/a", "project": "web-app", "title": "a"}]})).unwrap();
        let rows = json!({"session": "web-app/a", "rows": [
            {"kind": "user", "entry": {"text": "直して"}},
            {"kind": "resolve", "entry": {"requestId": "r1", "allow": false, "by": "user"}},
        ]});
        core.run("session.append", rows).unwrap();
    }
    let core = Core::open(&path).unwrap();
    let events = core.run("session.events", json!({"session": "web-app/a"})).unwrap();
    assert_eq!(events.as_array().map(Vec::len), Some(2));
    assert_eq!(events[1]["entry"]["allow"], false);
    assert_eq!(core.run("task.list", json!({})).unwrap()[0]["id"], "web-app/a", "タスクの状態も同じ DB に残る");
}

#[test]
fn an_id_with_only_a_side_chat_left_is_not_reused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    {
        let core = Core::open(&path).unwrap();
        let rows = json!({"session": "side:web-app/a", "rows": [{"kind": "user", "entry": {"text": "やあ"}}]});
        core.run("session.append", rows).unwrap();
    }
    let core = Core::open(&path).unwrap();
    core.run("project.add", json!({"root": "/w/web-app"})).unwrap();
    let task = core.run("task.add", json!({"project": "web-app", "title": "x", "slug": "a"})).unwrap();
    assert_eq!(task["id"], "web-app/a-2", "前のタスクの脇の会話を引き継がない");
}

#[test]
fn a_broken_db_is_an_error_so_the_app_can_fall_back_to_memory() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    std::fs::write(&path, "壊れたファイル").unwrap();
    assert!(Core::open(&path).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "壊れたファイル");
}

#[test]
fn every_registered_command_is_namespaced_and_has_an_object_schema() {
    for s in Core::new().specs() {
        assert!(s.id.contains('.'), "{}", s.id);
        assert_eq!(s.args["type"], "object", "{} の引数はオブジェクト", s.id);
    }
}
