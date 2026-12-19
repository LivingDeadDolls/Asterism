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
                error: CommandError::new(ErrorCode::NotFound, format!("コマンド `{command}` は登録されていません")),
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
    assert!(err.contains("登録されていません"), "{err}");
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
fn hook_and_help_need_no_home_and_hook_gives_up_on_a_silent_app() {
    let no_home = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_asterism"))
            .args(args)
            .env_remove("HOME")
            .env_remove("ASTERISM_HOME")
            .stdin(std::process::Stdio::null())
            .status()
            .unwrap()
            .code()
    };
    assert_eq!(no_home(&["help"]), Some(0));
    assert_eq!(no_home(&["hook", "claude", "PreToolUse"]), Some(0), "2 は PreToolUse の拒否になる");
    // 受け付けるだけで答えないアプリを、ツールの呼び出しごとに待ち続けない
    let h = home("silent");
    let _listener = std::os::unix::net::UnixListener::bind(socket_path(&h).unwrap()).unwrap();
    let started = std::time::Instant::now();
    assert_eq!(asterism(&h, &["hook", "claude", "PreToolUse"]).0, 0);
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());
}

#[test]
fn a_plain_file_at_the_socket_means_the_app_is_not_running() {
    let h = home("plain");
    std::fs::write(socket_path(&h).unwrap(), "").unwrap();
    assert_eq!(asterism(&h, &["status"]).0, 3);
}

#[test]
fn profile_list_refuses_an_unknown_profile_and_get_reads_array_elements() {
    let h = home("plist");
    assert_eq!(asterism(&h, &["config", "profile", "list", "--profile", "wrok"]).0, 2);
    std::fs::write(h.join("config.toml"), "[[hooks.on]]\nevent = \"any\"\nrun = \"x\"\n").unwrap();
    let (code, out, _) = asterism(&h, &["config", "get", "hooks.on.0.run"]);
    assert_eq!((code, out.trim()), (0, "\"x\""));
}

#[test]
fn get_shows_the_approval_rules_of_every_layer() {
    let h = home("rules");
    let repo = h.join("web-app");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(h.join("config.toml"), "[[approval.rules]]\naction = 'deny'\ncommand = 'rm *'\n").unwrap();
    std::fs::write(repo.join(".asterism.toml"), "[[approval.rules]]\naction = 'allow'\ncommand = 'ls'\n").unwrap();
    let (code, out, _) = asterism(&h, &["config", "get", "approval.rules", "--repo", repo.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}");
    let rules: Value = serde_json::from_str(&out).unwrap();
    let commands: Vec<_> = rules.as_array().unwrap().iter().map(|r| r["command"].as_str().unwrap()).collect();
    assert_eq!(commands, ["rm *", "ls"]);
    let (_, out, _) = asterism(&h, &["config", "get", "approval.rules.0.action"]);
    assert_eq!(out.trim(), "\"deny\"");
}

#[test]
fn set_fails_only_for_what_it_wrote() {
    let h = home("judge");
    let repo = h.join("web-app");
    std::fs::create_dir_all(&repo).unwrap();
    let repo = repo.to_str().unwrap();
    // エージェント別の上書きに書いた型違いは 1
    let over = "agents.profiles.claude.overrides.terminal.font_size";
    assert_eq!(asterism(&h, &["config", "set", over, "\"big\""]).0, 1);
    // 壊れた上書きが同じ階層にあっても、上書きの外のキーは 0
    assert_eq!(asterism(&h, &["config", "set", "terminal.font_size", "20", "--agent", "claude"]).0, 0);
    // ほかの階層の壊れた配列要素を、書いた階層のせいにしない
    std::fs::write(h.join("config.toml"), "[appearance]\ntask_card_meta = ['nope']\n").unwrap();
    let args = ["config", "set", "appearance", r##"{"accent":"#ff0000"}"##, "--layer", "repo", "--repo", repo];
    assert_eq!(asterism(&h, &args).0, 0);
    // 強い階層が同じキーを上書きしていても、書いた型違いは 1
    std::fs::write(std::path::Path::new(repo).join(".asterism.toml"), "[terminal]\nfont_size = 16\n").unwrap();
    assert_eq!(asterism(&h, &["config", "set", "terminal.font_size", "\"big\"", "--repo", repo]).0, 1);
}

#[test]
fn the_task_layer_uses_the_project_id_not_the_folder_name() {
    // 同じフォルダ名の 2 つ目のプロジェクトは web-app-2 になる。フォルダ名で引くと web-app のタスクの設定に書いてしまう
    let h = home("taskid");
    let second = h.join("other").join("web-app");
    std::fs::create_dir_all(&second).unwrap();
    let second = second.to_str().unwrap();
    let set = ["config", "set", "terminal.font_size", "20", "--layer", "task", "--repo", second];
    // slug だけでは、どのプロジェクトのタスクか決まらないので断る
    let (code, _, err) = asterism(&h, &[&set[..], &["--task", "fix"]].concat());
    assert_eq!(code, 2, "{err}");
    assert!(!h.join("tasks/web-app").exists());
    assert_eq!(asterism(&h, &[&set[..], &["--task", "web-app-2/fix"]].concat()).0, 0);
    assert!(h.join("tasks/web-app-2/fix.toml").exists());
    assert!(!h.join("tasks/web-app").exists());
    let (code, out, _) =
        asterism(&h, &["config", "get", "terminal.font_size", "--repo", second, "--task", "web-app-2/fix"]);
    assert_eq!((code, out.trim()), (0, "20"));
}

#[test]
fn set_by_array_index_fails_for_a_bad_element() {
    let h = home("index");
    let rule = r#"[{"action":"allow","command":"ls"},{"action":"deny","command":"rm"}]"#;
    assert_eq!(asterism(&h, &["config", "set", "approval.rules", rule]).0, 0);
    // 番号で書いた要素の警告は `approval.rules[1]` の形で出る。書いたキーの `.1` と同じものとみなす
    let (code, _, err) = asterism(&h, &["config", "set", "approval.rules.1", r#"{"action":"nope"}"#]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("approval.rules[1]"), "{err}");
    // 別の番号の壊れた要素のせいにはしない
    assert_eq!(asterism(&h, &["config", "set", "approval.rules.0", r#"{"action":"deny","command":"x"}"#]).0, 0);
    // 末尾に足す `+` も、足した位置の番号で確かめる
    let (code, _, err) = asterism(&h, &["config", "set", "approval.rules.+", r#"{"action":"nope"}"#]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("approval.rules[2]"), "{err}");
    assert_eq!(asterism(&h, &["config", "set", "approval.rules.+", r#"{"action":"deny","command":"y"}"#]).0, 0);
    let row = r#"{"id":"s","name":"n","project":"web-app","agent":"claude","prompt":"p","time":"09:00"}"#;
    assert_eq!(asterism(&h, &["config", "set", "schedules.list", &format!("[{row}]")]).0, 0);
    assert_eq!(asterism(&h, &["config", "set", "schedules.list.0.time", "09:60"]).0, 1);
    // キー割り当ては全階層を連結するので、警告の番号は既定値とグローバルの分だけ後ろにずれる
    let repo = h.join("web-app");
    std::fs::create_dir_all(&repo).unwrap();
    let repo = repo.to_str().unwrap();
    std::fs::write(h.join("config.toml"), "[[keybindings.bindings]]\nkey = 'cmd+k'\ncommand = 'nope'\nbad = 1\n")
        .unwrap();
    let bind = |key: &str, v: &str| asterism(&h, &["config", "set", key, v, "--layer", "repo", "--repo", repo]).0;
    let ok = r#"{"key":"cmd+j","command":"palette.files"}"#;
    assert_eq!(bind("keybindings.bindings", &format!("[{ok}]")), 0, "グローバルの壊れた要素のせいにしない");
    assert_eq!(bind("keybindings.bindings.0", ok), 0);
    assert_eq!(bind("keybindings.bindings.0", r#"{"key":"cmd+j","command":"palette.files","bad":1}"#), 1);
    assert_eq!(bind("keybindings.bindings.+", r#"{"key":"cmd+l","command":"palette.files","bad":1}"#), 1);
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

#[test]
fn secret_exec_runs_the_command_and_reports_unreadable_names_without_home() {
    let run = |value: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_asterism"))
            .args(["secret", "exec", "--", "sh", "-c", "printf %s \"$X\""])
            .env_remove("HOME")
            .env_remove("ASTERISM_HOME")
            .env("X", value)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // キーチェーンを指さない値は、そのまま渡して起動する
    assert_eq!(run("plain"), (Some(0), "plain".into(), String::new()));
    // 名前に使えない文字は、キーチェーンに聞く前に断る（実物のキーチェーンに触らない）
    let (code, out, err) = run("keychain:a b");
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(err.contains("X") && err.contains("a b"), "{err}");
}
