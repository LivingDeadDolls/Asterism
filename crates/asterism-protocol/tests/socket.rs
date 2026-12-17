//! 本物のソケットで、送り受け・誤りの扱い・二重起動・未起動を確かめる。

use std::{
    io::{BufRead, BufReader, Write},
    os::unix::{fs::PermissionsExt, net::UnixStream},
    path::{Path, PathBuf},
    sync::Arc,
};

use asterism_protocol::{
    client::{CallError, call},
    message::{Frame, Request, Response},
    server::{ServeError, serve},
};
use serde_json::{Value, json};

/// テストごとのソケット（macOS の長さの上限に収まる target/tmp の下）。
fn sock(name: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("p-{name}.sock"));
    // checkout の場所が深いとソケットのパスが macOS の上限（103 バイト）を超えるので、そのときは /tmp の下にする
    let p = if p.as_os_str().len() > 100 {
        PathBuf::from("/tmp").join(format!("asterism-protocol-test-{}-{name}.sock", std::process::id()))
    } else {
        p
    };
    let _ = std::fs::remove_file(&p);
    p
}

fn echo_server(path: &Path) -> asterism_protocol::server::Server {
    serve(
        path,
        Arc::new(|req| match req {
            Request::Hello => Response::Hello { app: "test".into(), protocol: 1 },
            Request::Commands => Response::Commands { commands: vec![] },
            Request::Run { command, args } => Response::Ok { value: json!({"command": command, "args": args}) },
        }),
    )
    .expect("serve")
}

#[test]
fn call_round_trips_and_the_socket_is_private() {
    let path = sock("roundtrip");
    let _server = echo_server(&path);
    assert_eq!(call(&path, Request::Hello).unwrap(), Response::Hello { app: "test".into(), protocol: 1 });
    let r = call(&path, Request::Run { command: "task.list".into(), args: json!({"a": 1}) }).unwrap();
    assert_eq!(r, Response::Ok { value: json!({"command": "task.list", "args": {"a": 1}}) });
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn bad_lines_get_protocol_errors_and_the_connection_stays_open() {
    let path = sock("errors");
    let _server = echo_server(&path);
    let stream = UnixStream::connect(&path).unwrap();
    let mut w = stream.try_clone().unwrap();
    let mut r = BufReader::new(stream);
    let mut ask = |line: &str| -> Frame {
        w.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut out = String::new();
        r.read_line(&mut out).unwrap();
        serde_json::from_str(&out).unwrap()
    };
    let is_protocol_error = |f: &Frame, want_id: u64| matches!(f, Frame::Response { id, response: Response::ProtocolError { .. }, .. } if *id == want_id);
    assert!(is_protocol_error(&ask("{not json"), 0));
    assert!(is_protocol_error(&ask(r#"{"kind":"request","v":99,"id":5,"request":{"op":"hello"}}"#), 5));
    assert!(is_protocol_error(&ask(r#"{"kind":"request","v":4,"id":6,"request":{"op":"fly"}}"#), 6));
    // 同じ接続で、正しい要求にはふつうに答える
    let ok = ask(r#"{"kind":"request","v":4,"id":7,"request":{"op":"hello"}}"#);
    assert_eq!(ok, Frame::response(7, Response::Hello { app: "test".into(), protocol: 1 }));
}

#[test]
fn a_second_server_on_a_live_socket_is_refused_and_stale_files_are_replaced() {
    let path = sock("twice");
    let first = echo_server(&path);
    assert!(matches!(
        serve(&path, Arc::new(|_| Response::Ok { value: Value::Null })),
        Err(ServeError::AlreadyRunning(_))
    ));
    drop(first);
    assert!(!path.exists(), "閉じたらソケットのファイルを消す");
    // ソケットでない同じ名前のファイルは消さずに誤りにする
    std::fs::write(&path, "data").unwrap();
    assert!(matches!(serve(&path, Arc::new(|_| Response::Ok { value: Value::Null })), Err(ServeError::Io(_))));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "data");
    std::fs::remove_file(&path).unwrap();
    // 古いソケットが残っていても（つながらなければ）開ける
    drop(std::os::unix::net::UnixListener::bind(&path).unwrap());
    let _again = echo_server(&path);
    assert!(call(&path, Request::Hello).is_ok());
}

#[test]
fn calling_without_a_server_says_the_app_is_not_running() {
    let path = sock("none");
    assert!(matches!(call(&path, Request::Hello), Err(CallError::NotRunning(_))));
}
