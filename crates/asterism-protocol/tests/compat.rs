//! 線に乗る形を固定する（互換性のテスト）。frames.json と、Rust で作ったメッセージの直列化が一致し、読み戻せること。

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
    event::{Cleanup, Event},
    id::TaskId,
};
use asterism_protocol::message::{Frame, Request, Response, VERSION};
use serde_json::{Value, json};

fn fixtures() -> Value {
    serde_json::from_str(include_str!("frames.json")).expect("frames.json")
}

#[test]
fn version_is_pinned() {
    assert_eq!(VERSION, 5, "版を上げたら frames.json の v も直す");
}

#[test]
fn every_frame_serializes_exactly_as_pinned_and_reads_back() {
    let f = fixtures();
    let cases: Vec<(&str, Frame)> = vec![
        ("hello", Frame::request(1, Request::Hello)),
        ("commands", Frame::request(2, Request::Commands)),
        (
            "run",
            Frame::request(
                3,
                Request::Run { command: "task.markDone".into(), args: json!({"task": "web-app/fix-login"}) },
            ),
        ),
        ("helloResponse", Frame::response(1, Response::Hello { app: "asterism".into(), protocol: 2 })),
        (
            "commandsResponse",
            Frame::response(
                2,
                Response::Commands {
                    commands: vec![CommandSpec {
                        id: "task.reopen".into(),
                        title: "対応済みを取り消す".into(),
                        args: json!({"type": "object"}),
                        when: Some("taskDone".into()),
                        hidden: true,
                    }],
                },
            ),
        ),
        ("ok", Frame::response(3, Response::Ok { value: Value::Null })),
        (
            "commandFailed",
            Frame::response(
                3,
                Response::CommandFailed {
                    error: CommandError::new(ErrorCode::Failed, "タスク `web-app/x` がない")
                },
            ),
        ),
        ("protocolError", Frame::response(0, Response::ProtocolError { message: "JSON として読めない".into() })),
        (
            "event",
            Frame::Event {
                v: 5,
                event: Event::TaskMarkedDone {
                    task: TaskId("web-app/fix-login".into()),
                    cleanup: Cleanup::WorktreeAndBranch,
                },
            },
        ),
        ("projectsChanged", Frame::Event { v: 5, event: Event::ProjectsChanged }),
        (
            "worktreeChanged",
            Frame::Event { v: 5, event: Event::WorktreeChanged { task: TaskId("web-app/fix-login".into()) } },
        ),
    ];
    for (name, frame) in cases {
        assert_eq!(serde_json::to_value(&frame).unwrap(), f[name], "{name} の形が変わった");
        assert_eq!(serde_json::from_value::<Frame>(f[name].clone()).unwrap(), frame, "{name} を読み戻せない");
    }
}

#[test]
fn run_without_args_reads_as_null_args() {
    let f: Frame = serde_json::from_value(
        json!({"kind": "request", "v": 5, "id": 9, "request": {"op": "run", "command": "task.list"}}),
    )
    .unwrap();
    assert_eq!(f, Frame::request(9, Request::Run { command: "task.list".into(), args: Value::Null }));
}
