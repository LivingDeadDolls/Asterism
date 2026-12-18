//! ビルドした `asterism` を実際に動かす。アプリの代わりに、偽の答えを返すソケットを立てる。

use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use asterism_protocol::{
    message::{Request, Response},
    server::{Server, serve},
    socket_path::socket_path,
};
use serde_json::{Value, json};

/// テストごとの ASTERISM_HOME（ソケットのパスの長さの上限に収まる target/tmp の下）。
fn home(name: &str) -> PathBuf {
    let h = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cli-{name}"));
    // checkout の場所が深いとソケットのパスが macOS の上限（103 バイト）を超えるので、そのときは /tmp の下にする
    let h = if h.join("asterism.sock").as_os_str().len() > 100 {
        PathBuf::from("/tmp").join(format!("asterism-cli-test-{}-{name}", std::process::id()))
    } else {
        h
    };
    let _ = std::fs::remove_dir_all(&h);
    std::fs::create_dir_all(&h).unwrap();
    h
}

fn asterism(home: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_asterism")).args(args).env("ASTERISM_HOME", home).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into(),
        String::from_utf8_lossy(&out.stderr).into(),
    )
}

fn fake_app(home: &Path) -> Server {
    serve(
        &socket_path(home).unwrap(),
        Arc::new(|req| match req {
            Request::Hello => Response::Hello { app: "asterism".into(), protocol: 1 },
            Request::Commands => Response::Commands {
                commands: vec![CommandSpec {
                    id: "task.list".into(),
                    title: "タスクの一覧".into(),
                    args: json!({"type": "object"}),
                    when: None,
                    hidden: true,
                }],
            },
            Request::Run { command, args } if command == "task.list" => {
                Response::Ok { value: json!([{"id": "web-app/a", "args": args}]) }
            }
            Request::Run { command, .. } => Response::CommandFailed {
                error: CommandError::new(ErrorCode::NotFound, format!("コマンド `{command}` は登録されていない")),
            },
        }),
    )
    .unwrap()
}

#[test]
fn without_the_app_remote_commands_exit_3_and_show_the_socket() {
    let h = home("down");
    let (code, _, err) = asterism(&h, &["run", "task.list"]);
    assert_eq!(code, 3);
    assert!(err.contains("起動していません") && err.contains("asterism.sock"), "{err}");
}

#[test]
fn run_commands_and_status_talk_to_the_app() {
    let h = home("up");
    let _app = fake_app(&h);
    let (code, out, _) = asterism(&h, &["run", "task.list", "x=1"]);
    assert_eq!(code, 0);
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap(), json!([{"id": "web-app/a", "args": {"x": 1}}]));
    let (code, out, _) = asterism(&h, &["commands", "--json"]);
    assert_eq!(code, 0);
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap()[0]["id"], "task.list");
    let (code, out, _) = asterism(&h, &["commands"]);
    assert_eq!((code, out.trim()), (0, "task.list  タスクの一覧"));
    let (code, _, err) = asterism(&h, &["run", "nope.x"]);
    assert_eq!(code, 1);
    assert!(err.contains("登録されていない"), "{err}");
    assert_eq!(asterism(&h, &["status"]).0, 0);
}

#[test]
fn config_works_without_the_app() {
    let h = home("config");
    let (code, out, _) = asterism(&h, &["config", "set", "terminal.font_size", "15"]);
    assert_eq!(code, 0, "{out}");
    let written = std::fs::read_to_string(h.join("config.toml")).unwrap();
    assert!(written.contains("font_size = 15"), "{written}");
    let (code, out, _) = asterism(&h, &["config", "get", "terminal.font_size"]);
    assert_eq!((code, out.trim()), (0, "15"));
    assert_eq!(asterism(&h, &["config", "validate"]).0, 0);
    std::fs::write(h.join("config.toml"), "[terminal]\nfont_size = 'big'\n").unwrap();
    let (code, out, _) = asterism(&h, &["config", "validate"]);
    assert_eq!(code, 1);
    assert!(out.contains("terminal.font_size"), "{out}");
    // 読み込みで無視される値（知らないキー・型違い）は、書けても失敗にする。ほかのキーの警告では失敗にしない
    let (code, _, err) = asterism(&h, &["config", "set", "terminal.no_such_key", "1"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("terminal.no_such_key"), "{err}");
    let (code, _, err) = asterism(&h, &["config", "set", "approval.rules", r#"[{"action":"maybe"}]"#]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(asterism(&h, &["config", "set", "terminal.cursor_blink", "true"]).0, 0);
    // 無いプロファイルを書いたら、default に書かずに止める（打ち間違い）
    let before = std::fs::read_to_string(h.join("config.toml")).unwrap();
    assert_eq!(asterism(&h, &["config", "set", "terminal.font_size", "20", "--profile", "wrok"]).0, 2);
    assert_eq!(std::fs::read_to_string(h.join("config.toml")).unwrap(), before);
    let (code, out, _) = asterism(&h, &["config", "schema"]);
    assert_eq!(code, 0);
    assert!(serde_json::from_str::<Value>(&out).unwrap()["properties"]["terminal"].is_object());
}

#[test]
fn usage_errors_exit_2() {
    let h = home("usage");
    assert_eq!(asterism(&h, &["fly"]).0, 2);
    assert_eq!(asterism(&h, &["config", "set", "only-key"]).0, 2);
    let (code, out, _) = asterism(&h, &["help"]);
    assert_eq!(code, 0);
    assert!(out.contains("asterism run"));
}
