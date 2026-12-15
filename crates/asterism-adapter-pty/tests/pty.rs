//! 本物の PTY で /bin/sh を一時フォルダで動かす（利用者の rc は読ませない: HOME を一時フォルダに、ENV を空に）。

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use asterism_adapter_pty::NativePty;
use asterism_terminal::{
    pty::SpawnSpec,
    terminals::{Output, Terminals},
};

fn spec(dir: &std::path::Path) -> SpawnSpec {
    SpawnSpec {
        cwd: dir.to_path_buf(),
        program: "/bin/sh".into(),
        args: vec![],
        env: vec![
            ("HOME".into(), dir.to_string_lossy().into_owned()),
            ("ENV".into(), String::new()),
            ("PS1".into(), "$ ".into()),
        ],
        cols: 100,
        rows: 30,
    }
}

/// 条件が満たされるまで待つ（最大 5 秒）。
fn eventually(what: &str, mut ok: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < Duration::from_secs(5), "{what} にならない");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn alive(pid: u32) -> bool {
    // SAFETY: シグナル 0 は存在の確認だけ
    unsafe { libc_kill(pid as i32, 0) == 0 }
}

unsafe extern "C" {
    #[link_name = "kill"]
    fn libc_kill(pid: i32, sig: i32) -> i32;
}

#[test]
fn a_real_shell_runs_commands_reports_the_foreground_and_stops_on_close() {
    let dir = tempfile::tempdir().unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let (id, created) = t.open("web/a", "terminal", &spec(dir.path()), Some("echo started-$((40+2))")).unwrap();
    assert!(created);
    eventually("流したコマンドの出力", || t.read(&id, 4096).unwrap().contains("started-42"));

    // 出力は受け口にバイトのまま届く（日本語は塊の境目で割れうるので、受け側でつなぐ）
    let got = Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    let g = got.clone();
    t.attach(
        &id,
        Arc::new(move |o: &Output| {
            if let Output::Data(d) = o {
                g.lock().unwrap().extend_from_slice(d)
            }
        }),
    );
    t.write(&id, "printf '%s\\n' 日本語 && pwd\r".as_bytes()).unwrap();
    eventually("日本語の出力", || String::from_utf8_lossy(&got.lock().unwrap()).contains("日本語"));
    let cwd = dir.path().canonicalize().unwrap();
    eventually("作業フォルダ", || t.read(&id, 4096).unwrap().contains(cwd.to_str().unwrap()));

    // 同じタスクとパネルで開き直しても、流さない
    let (again, created) = t.open("web/a", "terminal", &spec(dir.path()), Some("echo started-$((40+2))")).unwrap();
    assert_eq!((again.as_str(), created), (id.as_str(), false));

    // 前面で動いているもの
    assert_eq!(t.list()[0].foreground, None, "何も動いていないときはシェル自身");
    t.write(&id, b"sleep 30\r").unwrap();
    eventually("前面が sleep", || t.list()[0].foreground.as_deref() == Some("sleep"));
    assert!(t.list()[0].busy);

    let pid = t.list()[0].pid.unwrap();
    assert!(alive(pid));
    t.close(&id).unwrap();
    eventually("閉じた後にシェルがいない", || !alive(pid));
    assert!(t.list().is_empty());
    assert_eq!(std::str::from_utf8(&"日本語".as_bytes()[..3]).unwrap(), "日");
}

#[test]
fn a_missing_folder_is_an_error() {
    let t = Terminals::new(Arc::new(NativePty));
    let mut s = spec(std::path::Path::new("/"));
    s.cwd = "/nope/does-not-exist".into();
    assert!(t.open("web/a", "p", &s, None).unwrap_err().contains("フォルダではありません"));
}
