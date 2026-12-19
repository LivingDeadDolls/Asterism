//! フックを本物のシェルと、手元の TCP（127.0.0.1。外のネットワークには出ない）で動かす。

use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    thread,
};

use asterism_adapter_hooks::run_hook;
use asterism_config::model::{hooks::Hook, notifications::AgentEvent};

fn hook(run: Option<&str>, webhook: Option<String>, timeout_secs: u32) -> Hook {
    Hook {
        event: AgentEvent::Any,
        agent: "*".into(),
        repo: "*".into(),
        run: run.map(String::from),
        webhook,
        timeout_secs,
    }
}

#[test]
fn run_gets_the_event_in_the_worktree() {
    let t = tempfile::tempdir().unwrap();
    let r = run_hook(
        &hook(Some("printf '%s' \"$ASTERISM_EVENT\" > got.json"), None, 5),
        r#"{"event":"turn_finished"}"#,
        t.path(),
    );
    assert_eq!(r.run, Some(Ok(())));
    assert_eq!(fs::read_to_string(t.path().join("got.json")).unwrap(), r#"{"event":"turn_finished"}"#);
}

#[test]
fn failures_and_timeouts_carry_the_reason() {
    let t = tempfile::tempdir().unwrap();
    let failed = run_hook(&hook(Some("echo nope >&2; exit 3"), None, 5), "{}", t.path()).run.unwrap().unwrap_err();
    assert!(failed.contains("nope"), "{failed}");
    // sh が子を待つ形にして、子の sleep も止まることを見る（子の pid をファイルに残し、その pid だけを調べる）
    let slow = run_hook(&hook(Some("sleep 30 & echo $! > child.pid; wait $!; true"), None, 1), "{}", t.path())
        .run
        .unwrap()
        .unwrap_err();
    assert!(slow.contains("停止しました"), "{slow}");
    let pid = fs::read_to_string(t.path().join("child.pid")).unwrap().trim().to_string();
    let alive = || std::process::Command::new("kill").args(["-0", &pid]).status().unwrap().success();
    let start = std::time::Instant::now();
    while alive() && start.elapsed() < std::time::Duration::from_secs(2) {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(!alive(), "時間切れのフックの子のプロセスが残っている");
    let bad_url =
        run_hook(&hook(None, Some("file:///etc/passwd".into()), 1), "{}", t.path()).webhook.unwrap().unwrap_err();
    assert!(bad_url.contains("http"), "{bad_url}");
    // 失敗の理由に URL のパス・クエリ（秘密の文字）を出さない
    let refused =
        run_hook(&hook(None, Some("http://127.0.0.1:1/hook/SECRET?token=SECRET[x]".into()), 2), "{}", t.path())
            .webhook
            .unwrap()
            .unwrap_err();
    assert!(!refused.contains("SECRET") && refused.contains("127.0.0.1"), "{refused}");
}

#[test]
fn a_hook_with_a_lot_of_stderr_finishes_and_keeps_the_end_of_it() {
    let t = tempfile::tempdir().unwrap();
    // パイプの容量（64KB 前後）を超える量を書いても止まらない。失敗の理由には終わりの方が出る
    let ok = run_hook(&hook(Some("head -c 300000 /dev/zero | tr '\\0' x >&2"), None, 5), "{}", t.path());
    assert_eq!(ok.run, Some(Ok(())));
    let failed = run_hook(
        &hook(Some("head -c 300000 /dev/zero | tr '\\0' x >&2; echo LAST >&2; exit 1"), None, 5),
        "{}",
        t.path(),
    )
    .run
    .unwrap()
    .unwrap_err();
    assert!(failed.ends_with("LAST"), "{failed}");
}

#[test]
fn webhook_posts_the_event_as_json() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/hook?token=s3cret[x]", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = vec![0u8; 4096];
        let mut got = String::new();
        // 本文まで読む（ヘッダーの後に JSON が来る）
        while !got.contains("turn_finished") {
            let n = s.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            got.push_str(&String::from_utf8_lossy(&buf[..n]));
        }
        s.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n").unwrap();
        got
    });
    let t = tempfile::tempdir().unwrap();
    let r = run_hook(&hook(None, Some(url), 5), r#"{"event":"turn_finished"}"#, t.path());
    assert_eq!(r.webhook, Some(Ok(())));
    let request = server.join().unwrap();
    // [x] も glob にせずそのまま（--globoff が設定ファイルの URL にも効く）
    assert!(request.starts_with("POST /hook?token=s3cret[x] "), "設定ファイルで渡した URL のとおりに送る: {request}");
    assert!(request.to_ascii_lowercase().contains("content-type: application/json"));
}
