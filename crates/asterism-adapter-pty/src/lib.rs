//! PTY の adapter。portable-pty で起動し、asterism-terminal の port（`Pty`）を実装する。
//! 出力は読み取りのスレッドがためて、まとめのスレッドが少し待ってから渡す。子の終了は、ためた出力を渡し切ってから知らせる
//! （どれも呼び出し側のスレッドで待たない）。

use std::{
    io::{Read, Write},
    path::Path,
    process::Command,
    sync::{Arc, Condvar, Mutex},
    time::Duration,
};

mod ports;
pub mod saved_store;
pub mod which;

use asterism_terminal::pty::{ExitFn, Listening, OutputFn, Pty, PtyProcess, SpawnSpec};
use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};

/// 読み取りの 1 回の大きさ。
const READ_CHUNK: usize = 64 * 1024;
/// 出力をまとめる時間。本物の PTY は速い出力でも 1 回の読み取りが平均 13 バイト程度（seq 1 200000 で 11 万回）なので、
/// 読んだ塊をそのまま画面に送ると、メッセージが詰まって画面が固まる。最初の 1 バイトからこの時間だけ待ってまとめて渡す
const BATCH: Duration = Duration::from_millis(8);
/// これだけたまったら、待たずに渡す
const BATCH_MAX: usize = 256 * 1024;
/// 子が終わってから、最後の出力を読み終えるのを待つ上限（バックグラウンドの子孫が端末を持ったままだと、読み取りは終わらないため）
const DRAIN: Duration = Duration::from_millis(300);

/// 読み取りとまとめのスレッドが分け合う、まだ渡していない出力。
#[derive(Default)]
struct Pending {
    buf: Vec<u8>,
    /// 子が終わった（残りを渡し切ったら終了を知らせる）
    exited: bool,
    /// 読み取りが終わった（出力の終わりまで読んだ）
    eof: bool,
    /// 終了を知らせた後（読んだ出力は捨てる）
    closed: bool,
}

#[derive(Default)]
pub struct NativePty;

struct Proc {
    pid: Option<u32>,
    master: Box<dyn MasterPty + Send>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    /// 前面のグループとその名前（グループが変わったときだけ ps を呼ぶ）
    front: std::cell::RefCell<Option<(libc::pid_t, String)>>,
    /// シェル自身のコマンド名（初めて前面にほかのものが出たときに読む。起動した直後はまだ exec していないことがある）
    shell: std::cell::RefCell<Option<String>>,
    /// シェルを回収した（pid はもう別のプロセスに使い回されうるので、シグナルを送らない）
    reaped: Arc<std::sync::atomic::AtomicBool>,
    /// 出力を流し込んだ画面（`screen`。エージェントの承認の画面を見分けるため。消された行は残らない）
    screen: Arc<Mutex<vt100::Parser>>,
}

fn lock(p: &Mutex<Pending>) -> std::sync::MutexGuard<'_, Pending> {
    p.lock().unwrap_or_else(|e| e.into_inner())
}

fn screen_size(n: u16) -> std::num::NonZeroU16 {
    std::num::NonZeroU16::new(n).unwrap_or(std::num::NonZeroU16::MIN)
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize { cols: cols.max(1), rows: rows.max(1), pixel_width: 0, pixel_height: 0 }
}

impl Pty for NativePty {
    fn which(&self, names: &[String]) -> Vec<String> {
        which::find(names, which::search_dirs())
    }

    fn listening(&self, roots: &[u32]) -> Vec<Listening> {
        ports::listening(roots)
    }

    fn spawn(&self, spec: &SpawnSpec, on_output: OutputFn, on_exit: ExitFn) -> Result<Box<dyn PtyProcess>, String> {
        if !spec.cwd.is_dir() {
            return Err(format!("{} はフォルダではありません", spec.cwd.display()));
        }
        let pair = native_pty_system().openpty(size(spec.cols, spec.rows)).map_err(|e| e.to_string())?;
        let mut cmd = CommandBuilder::new(&spec.program);
        cmd.args(&spec.args);
        cmd.cwd(&spec.cwd);
        // Finder から起動した .app には LANG が無く、日本語の入力と表示が崩れる。無いときだけ入れる
        for (k, v) in [("LANG", "en_US.UTF-8"), ("TERM", "xterm-256color"), ("COLORTERM", "truecolor")] {
            if cmd.get_env(k).is_none() {
                cmd.env(k, v);
            }
        }
        // 起動元のアプリ（T3 Code・Claude Code・Orca など）が自分の子のために入れた変数は渡さない
        for (k, _) in std::env::vars_os() {
            if asterism_terminal::env::is_foreign(&k.to_string_lossy()) {
                cmd.env_remove(&k);
            }
        }
        for (k, v) in &spec.env {
            cmd.env(k, v);
        }
        let mut child = pair.slave.spawn_command(cmd).map_err(|e| format!("{} を起動できません: {e}", spec.program))?;
        drop(pair.slave);
        let pid = child.process_id();
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        let pending = Arc::new((Mutex::new(Pending::default()), Condvar::new()));
        let screen = Arc::new(Mutex::new(vt100::Parser::new(screen_size(spec.rows), screen_size(spec.cols), 0)));
        let painted = screen.clone();
        let p = pending.clone();
        std::thread::spawn(move || {
            let mut buf = vec![0u8; READ_CHUNK];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let mut g = lock(&p.0);
                if g.closed {
                    break;
                }
                g.buf.extend_from_slice(&buf[..n]);
                drop(g);
                p.1.notify_one();
            }
            lock(&p.0).eof = true;
            p.1.notify_one();
        });
        let p = pending.clone();
        let reaped = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = reaped.clone();
        std::thread::spawn(move || {
            let _ = child.wait();
            done.store(true, std::sync::atomic::Ordering::SeqCst);
            lock(&p.0).exited = true;
            p.1.notify_one();
        });
        std::thread::spawn(move || {
            let (m, cv) = &*pending;
            // 子が終わった時刻（そこから DRAIN だけ、最後の出力の読み取りを待つ）
            let mut exited_at: Option<std::time::Instant> = None;
            loop {
                let mut g = lock(m);
                // 子が終わってから DRAIN を過ぎたら、出力が続いていても（PTY を受け継いだ孫が書き続けていても）終わりにする
                let done = loop {
                    if g.exited {
                        let since = *exited_at.get_or_insert_with(std::time::Instant::now);
                        if g.eof || since.elapsed() >= DRAIN {
                            break true;
                        }
                        if !g.buf.is_empty() {
                            break false;
                        }
                        // 上で比べた後に DRAIN を過ぎていることがある（引き算で panic させない）
                        g = cv
                            .wait_timeout(g, DRAIN.saturating_sub(since.elapsed()))
                            .unwrap_or_else(|e| e.into_inner())
                            .0;
                    } else if g.buf.is_empty() {
                        g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
                    } else {
                        break false;
                    }
                };
                if !g.buf.is_empty() {
                    if g.buf.len() < BATCH_MAX && !g.exited {
                        drop(g);
                        std::thread::sleep(BATCH);
                        g = lock(m);
                    }
                    let chunk = std::mem::take(&mut g.buf);
                    if done {
                        g.closed = true;
                    }
                    drop(g);
                    painted.lock().unwrap_or_else(|e| e.into_inner()).process(&chunk);
                    on_output(&chunk);
                    if !done {
                        continue;
                    }
                } else {
                    g.closed = true;
                    drop(g);
                }
                on_exit();
                break;
            }
        });
        Ok(Box::new(Proc {
            pid,
            master: pair.master,
            writer: Arc::new(Mutex::new(writer)),
            front: Default::default(),
            shell: Default::default(),
            reaped,
            screen,
        }))
    }
}

fn write_to(writer: &Mutex<Box<dyn Write + Send>>, data: &[u8]) -> Result<(), String> {
    let mut w = writer.lock().unwrap_or_else(|e| e.into_inner());
    w.write_all(data).and_then(|()| w.flush()).map_err(|e| e.to_string())
}

impl PtyProcess for Proc {
    fn pid(&self) -> Option<u32> {
        self.pid
    }

    fn write(&mut self, data: &[u8]) -> Result<(), String> {
        write_to(&self.writer, data)
    }

    fn input(&self) -> Option<asterism_terminal::pty::InputFn> {
        let writer = self.writer.clone();
        Some(Arc::new(move |data: &[u8]| write_to(&writer, data)))
    }

    fn line_editor_ready(&self) -> Option<asterism_terminal::pty::ReadyFn> {
        let fd = self.master.as_raw_fd()?;
        Some(Arc::new(move || {
            // master から読む termios は相手（シェルの側）の設定。行エディタは ICANON も ECHO も外す
            // （.zshrc の 1 文字の問い read -k 1 は ICANON だけを外すので、そこへ長い行を答えとして渡さない）
            let mut t: libc::termios = unsafe { std::mem::zeroed() };
            unsafe { libc::tcgetattr(fd, &mut t) == 0 && t.c_lflag & (libc::ICANON | libc::ECHO) == 0 }
        }))
    }

    fn resize(&mut self, cols: u16, rows: u16) -> Result<(), String> {
        self.screen.lock().unwrap_or_else(|e| e.into_inner()).set_size(screen_size(rows), screen_size(cols));
        self.master.resize(size(cols, rows)).map_err(|e| e.to_string())
    }

    fn screen(&self) -> Option<String> {
        Some(self.screen.lock().unwrap_or_else(|e| e.into_inner()).screen().contents())
    }

    fn foreground_group(&self) -> Option<u32> {
        let group = self.master.process_group_leader()? as u32;
        (Some(group) != self.pid).then_some(group)
    }

    fn foreground(&self) -> Option<String> {
        let group = self.master.process_group_leader()?;
        let mut front = self.front.borrow_mut();
        if Some(group as u32) == self.pid {
            // シェルに戻ったら忘れる（グループの番号は使い回される）
            *front = None;
            return None;
        }
        match &*front {
            Some((g, name)) if *g == group => Some(name.clone()),
            _ => {
                let name = command_name(group).unwrap_or_else(|| format!("pid {group}"));
                let mut shell = self.shell.borrow_mut();
                if shell.is_none() {
                    *shell = self.pid.and_then(|p| command_name(p as libc::pid_t));
                }
                // fork から exec までのあいだはシェルと同じ名前が読める。覚えると exec した後も古い名前のままになるので、覚えずに次も読む
                if shell.as_deref() != Some(name.as_str()) {
                    *front = Some((group, name.clone()));
                }
                Some(name)
            }
        }
    }

    fn hangup(&mut self) {
        if self.reaped.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        if let Some(pid) = self.pid {
            // シェルはセッションの先頭なので、プロセスグループの番号は pid と同じ。中で動いているものにも届くよう、前面のグループにも送る
            // SAFETY: killpg はシグナルを送るだけで、メモリには触らない
            unsafe {
                libc::killpg(pid as libc::pid_t, libc::SIGHUP);
                if let Some(front) = self.master.process_group_leader() {
                    libc::killpg(front, libc::SIGHUP);
                }
            }
        }
    }
}

/// プロセスのコマンド名（`ps -o comm=`。パスなら最後の部分）。
fn command_name(pid: libc::pid_t) -> Option<String> {
    let out = Command::new("ps").args(["-o", "comm=", "-p", &pid.to_string()]).output().ok()?;
    let comm = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let name = Path::new(&comm).file_name()?.to_string_lossy().trim_start_matches('-').to_string();
    (!name.is_empty()).then_some(name)
}
