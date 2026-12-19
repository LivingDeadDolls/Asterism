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
            true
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
fn the_foreground_name_read_before_exec_is_not_kept() {
    // 前面のグループの先頭が、しばらくシェルと同じ名前（fork した後、exec する前）でいてから exec する
    let dir = tempfile::tempdir().unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let (id, _) = t.open("web/a", "exec", &spec(dir.path()), Some("sh -c 'sleep 1; exec sleep 30'")).unwrap();
    eventually("前面が sh", || t.foreground(&id).unwrap().as_deref() == Some("sh"));
    eventually("exec した後は前面が sleep", || t.foreground(&id).unwrap().as_deref() == Some("sleep"));
    t.close(&id).unwrap();
}

#[test]
fn a_launched_agent_is_learned_by_the_first_program_in_front_even_when_watched_closely() {
    // 起動した直後から前面を絶えず見ても、プロンプトが起動のコマンドを読む前を「起動できなかった」と取り違えない
    let dir = tempfile::tempdir().unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let (id, _) = t.open("web/a", "agent", &spec(dir.path()), Some("sh -c 'sleep 0.3; exec sleep 30'")).unwrap();
    t.set_launched_agent(&id, "my-agent".into()).unwrap();
    let start = Instant::now();
    while t.foreground(&id).unwrap().as_deref() != Some("sleep") {
        assert!(start.elapsed() < Duration::from_secs(5), "前面が sleep にならない");
        t.poll_status();
    }
    // フックが届いた（承認待ちが分かる）ことにする。前面を覚えたかだけを見る
    let session = asterism_terminal::saved::AgentSession { agent: "my-agent".into(), id: Some("s".into()) };
    t.set_agent_session(&id, session).unwrap();
    if let Err(e) = t.write_to_agent(&id, b"", true) {
        panic!("{e}");
    }
    t.close(&id).unwrap();
}

#[test]
fn a_long_start_command_runs_once_the_line_editor_is_waiting() {
    // 行の入力のままだと、macOS は 1 行 1023 バイトを超えた分を改行ごと捨てる。zsh の行エディタが待ち始めてから書けば動く
    let dir = tempfile::tempdir().unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let mut s = spec(dir.path());
    s.program = "/bin/zsh".into();
    s.args = vec!["-f".into(), "-i".into()];
    let long = format!("echo long-{}-$((40+2))", "x".repeat(1500));
    let (id, _) = t.open("web/a", "long", &s, Some(&long)).unwrap();
    eventually("長いコマンドの出力", || t.read(&id, 16384).unwrap().contains("x-42"));
    t.close(&id).unwrap();
}

#[test]
fn a_long_line_waits_for_a_slow_shell_and_drops_the_half_typed_input() {
    // 起動に時間のかかるシェル（.zshrc で 1 秒待つ）。長い起動のコマンドは行エディタを待って書き、待つ間の打ちかけは Ctrl-U で消す
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".zshrc"), "sleep 1\n").unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let mut s = spec(dir.path());
    s.program = "/bin/zsh".into();
    s.args = vec!["-i".into()];
    s.env.push(("ZDOTDIR".into(), dir.path().to_string_lossy().into_owned()));
    let long = format!("echo long-{}-$((40+2))", "x".repeat(1500));
    let (id, _) = t.open("web/a", "slow", &s, Some(&long)).unwrap();
    // 改行の無い打ちかけ（長いコマンドの前につながると zzzecho … になって動かない）
    t.write(&id, b"zzz").unwrap();
    eventually("長いコマンドの出力", || t.read(&id, 32768).unwrap().contains("x-42"));
    assert!(!t.read(&id, 32768).unwrap().contains("command not found"));
    // 起動の途中に書いた長い行（動いているシェルへの再開）も欠けない
    let (id2, _) = t.open("web/a", "slow2", &s, None).unwrap();
    t.write(&id2, format!("echo again-{}-$((40+2))\r", "y".repeat(1500)).as_bytes()).unwrap();
    eventually("起動の途中に書いた長い行の出力", || t.read(&id2, 32768).unwrap().contains("y-42"));
    t.close(&id).unwrap();
    t.close(&id2).unwrap();
}

#[test]
fn an_answer_to_a_question_in_zshrc_gets_through_while_a_long_line_waits() {
    // 起動の途中に .zshrc が端末から読む（read・ssh-add など）。待つ間も入力は止めずに届く
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".zshrc"), "read x; echo got-$x\n").unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let mut s = spec(dir.path());
    s.program = "/bin/zsh".into();
    s.args = vec!["-i".into()];
    s.env.push(("ZDOTDIR".into(), dir.path().to_string_lossy().into_owned()));
    let long = format!("echo long-{}-$((40+2))", "x".repeat(1500));
    let (id, _) = t.open("web/a", "ask", &s, Some(&long)).unwrap();
    t.write(&id, b"ok\r").unwrap();
    eventually("問いへの答えと長いコマンドの出力", || {
        let out = t.read(&id, 32768).unwrap();
        out.contains("got-ok") && out.contains("x-42")
    });
    t.close(&id).unwrap();
}

#[test]
fn a_missing_folder_is_an_error() {
    let t = Terminals::new(Arc::new(NativePty));
    let mut s = spec(std::path::Path::new("/"));
    s.cwd = "/nope/does-not-exist".into();
    assert!(t.open("web/a", "p", &s, None).unwrap_err().contains("フォルダではありません"));
}

/// 速い出力（seq）は、読み取り 1 回に大きくまとまって届くか（画面に細かい塊が大量に届かないか）。数は stderr に出す。
#[test]
fn fast_output_arrives_in_large_chunks() {
    let dir = tempfile::tempdir().unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let (id, _) = t.open("web/a", "p", &spec(dir.path()), None).unwrap();
    let stats = Arc::new(std::sync::Mutex::new((0usize, 0usize, 0usize))); // 回数・合計・最大
    let s = stats.clone();
    t.attach(
        &id,
        Arc::new(move |o: &Output| {
            if let Output::Data(d) = o {
                let mut st = s.lock().unwrap();
                st.0 += 1;
                st.1 += d.len();
                st.2 = st.2.max(d.len());
            }
            true
        }),
    );
    // 打った行の表示に出る文字（done-seq など）で見ると、出力が終わる前に通る。終わったときの出力にだけ出る文字で見る
    t.write(&id, b"seq 1 200000; echo done-$((40+2))\r").unwrap();
    eventually("seq が終わる", || t.read(&id, 64).unwrap().contains("done-42"));
    let (n, total, max) = *stats.lock().unwrap();
    eprintln!(
        "seq 1 200000: 読み取り {n} 回、合計 {total} バイト、1 回の最大 {max} バイト、平均 {} バイト",
        total / n.max(1)
    );
    assert!(total > 1_000_000 && max >= 1024, "まとまって届いていない: {n} 回 {total} バイト 最大 {max}");
    t.close(&id).unwrap();
}

#[test]
fn the_exit_is_reported_even_while_a_grandchild_keeps_writing() {
    let dir = tempfile::tempdir().unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    let mut s = spec(dir.path());
    // PTY を受け継いだ孫が書き続けたまま、シェルだけが終わる
    s.args = vec!["-c".into(), "(while :; do echo x; done) & sleep 0.2".into()];
    let (id, _) = t.open("web/a", "busy", &s, None).unwrap();
    let exited = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let e = exited.clone();
    t.attach(
        &id,
        Arc::new(move |o: &Output| {
            if matches!(o, Output::Exit) {
                e.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            true
        }),
    );
    eventually("終わる", || exited.load(std::sync::atomic::Ordering::SeqCst));
    // 孫を止める（PTY が閉じれば SIGHUP で終わるが、念のため同じ名前の子を探さずに PTY を閉じる）
    let _ = t.close(&id);
}

#[test]
fn the_last_output_of_a_short_command_arrives_before_the_exit() {
    let dir = tempfile::tempdir().unwrap();
    let t = Terminals::new(Arc::new(NativePty));
    for i in 0..20 {
        let mut s = spec(dir.path());
        s.args = vec!["-c".into(), format!("printf 'END{i}'")];
        let (id, _) = t.open("web/a", &format!("p{i}"), &s, None).unwrap();
        let got = Arc::new(std::sync::Mutex::new((String::new(), false)));
        let g = got.clone();
        t.attach(
            &id,
            Arc::new(move |o: &Output| {
                let mut st = g.lock().unwrap();
                match o {
                    Output::Data(d) if !st.1 => st.0.push_str(&String::from_utf8_lossy(d)),
                    Output::Exit => st.1 = true,
                    _ => {}
                }
                true
            }),
        );
        eventually("終わる", || got.lock().unwrap().1);
        assert!(got.lock().unwrap().0.contains(&format!("END{i}")), "終了の知らせより前に、最後の出力が届く");
    }
}

#[test]
fn the_screen_shows_what_is_painted_now_without_lines_the_program_erased() {
    use asterism_terminal::pty::Pty;
    let dir = tempfile::tempdir().unwrap();
    let mut spec = spec(dir.path());
    // 承認の画面を出してから、その行を消して描き直す（Claude Code が答えた後に画面を描き直すのと同じ）
    spec.args = vec!["-c".into(), r"printf 'Do you want to proceed?\n\033[1A\033[2Kdone\n'; sleep 5".into()];
    let proc = NativePty.spawn(&spec, Arc::new(|_: &[u8]| {}), Arc::new(|| {})).unwrap();
    eventually("描き直した画面", || proc.screen().is_some_and(|s| s.contains("done")));
    assert!(!proc.screen().unwrap().contains("Do you want"), "{:?}", proc.screen());
}
