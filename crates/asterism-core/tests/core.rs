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

    core.run("task.add", json!({"project": "web-app", "title": "Fix login"})).unwrap();
    core.run("task.markDone", json!({"task": "web-app/fix-login"})).unwrap();

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[1], Event::TaskMarkedDone { task: TaskId("web-app/fix-login".into()), cleanup: Cleanup::None });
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
fn every_registered_command_is_namespaced_and_has_an_object_schema() {
    for s in Core::new().specs() {
        assert!(s.id.contains('.'), "{}", s.id);
        assert_eq!(s.args["type"], "object", "{} の引数はオブジェクト", s.id);
    }
}
