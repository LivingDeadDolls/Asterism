//! PTY の adapter。portable-pty で起動し、asterism-terminal の port（`Pty`）を実装する。
//! 出力は読み取りのスレッドが、子の終了は回収のスレッドが知らせる（呼び出し側のスレッドで待たない）。

use std::{
    io::{Read, Write},
    path::Path,
    process::Command,
};

use asterism_terminal::pty::{ExitFn, OutputFn, Pty, PtyProcess, SpawnSpec};
use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};

/// 読み取りの 1 回の上限。出力が速いときは、この大きさにまとまって届く（画面が細かい塊で詰まらないように）。
const READ_CHUNK: usize = 64 * 1024;

#[derive(Default)]
pub struct NativePty;

struct Proc {
    pid: Option<u32>,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize { cols: cols.max(1), rows: rows.max(1), pixel_width: 0, pixel_height: 0 }
}

impl Pty for NativePty {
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
        for (k, v) in &spec.env {
            cmd.env(k, v);
        }
        let mut child = pair.slave.spawn_command(cmd).map_err(|e| format!("{} を起動できません: {e}", spec.program))?;
        drop(pair.slave);
        let pid = child.process_id();
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        std::thread::spawn(move || {
            let mut buf = vec![0u8; READ_CHUNK];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                on_output(&buf[..n]);
            }
        });
        std::thread::spawn(move || {
            let _ = child.wait();
            on_exit();
        });
        Ok(Box::new(Proc { pid, master: pair.master, writer }))
    }
}

impl PtyProcess for Proc {
    fn pid(&self) -> Option<u32> {
        self.pid
    }

    fn write(&mut self, data: &[u8]) -> Result<(), String> {
        self.writer.write_all(data).and_then(|()| self.writer.flush()).map_err(|e| e.to_string())
    }

    fn resize(&mut self, cols: u16, rows: u16) -> Result<(), String> {
        self.master.resize(size(cols, rows)).map_err(|e| e.to_string())
    }

    fn foreground(&self) -> Option<String> {
        let group = self.master.process_group_leader()?;
        if Some(group as u32) == self.pid {
            return None;
        }
        Some(command_name(group).unwrap_or_else(|| format!("pid {group}")))
    }

    fn hangup(&mut self) {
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
