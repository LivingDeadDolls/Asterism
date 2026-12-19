//! asterism-scm の `CommandRunner` の実装: コミットのメッセージを作るコマンド（設定 `scm.commit_message.command`）をシェルで動かす。

use std::{
    ffi::OsString,
    io::{Read, Write},
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use asterism_scm::commit_message::CommandRunner;

/// `/bin/sh -c` で動かす。`path` を渡すと環境変数 PATH にする（Finder から起動した .app の PATH には claude などが無いため）
#[derive(Debug, Clone, Default)]
pub struct Shell {
    pub path: Option<OsString>,
}

impl CommandRunner for Shell {
    fn run(&self, dir: &Path, command: &str, input: &str, limit: Duration, max: usize) -> Result<String, String> {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", command])
            .current_dir(dir)
            // 自分のプロセスグループで動かし、時間切れのときは子のプロセスも含めて止める
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(p) = &self.path {
            cmd.env("PATH", p);
        }
        let mut child = cmd.spawn().map_err(|e| format!("`{command}` を起動できません: {e}"))?;
        // 書く・読むを別のスレッドで（大きな入力を書いている間に出力のパイプが詰まって、互いに待たないように）
        let mut stdin = child.stdin.take();
        let input = input.to_string();
        thread::spawn(move || {
            // 読まずに終わるコマンドには書けない（その失敗は終了の仕方で分かる）
            let _ = stdin.as_mut().map(|s| s.write_all(input.as_bytes()));
        });
        let read = |r: Option<Box<dyn Read + Send>>, keep: usize| {
            let (tx, rx) = mpsc::channel();
            if let Some(r) = r {
                thread::spawn(move || {
                    let mut buf = Vec::new();
                    // 上限を超えた分は読み捨てる（止めると子がパイプで待ったままになる）
                    let mut r = r;
                    let _ = r.by_ref().take(keep as u64).read_to_end(&mut buf);
                    let _ = std::io::copy(&mut r, &mut std::io::sink());
                    let _ = tx.send(buf);
                });
            }
            rx
        };
        let stdout = read(child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>), max);
        let stderr = read(child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>), 8 * 1024);
        let start = Instant::now();
        let status = loop {
            if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
                break s;
            }
            if start.elapsed() > limit {
                // SAFETY: killpg はシグナルを送るだけで、メモリには触らない。まだ回収していないので pid は使い回されていない
                unsafe {
                    libc::killpg(child.id() as libc::pid_t, libc::SIGKILL);
                }
                let _ = child.wait();
                return Err(format!("`{command}` が {} 秒で終了しないため停止しました", limit.as_secs()));
            }
            thread::sleep(Duration::from_millis(20));
        };
        // 子孫がパイプを持ったまま残っていても待ち続けない
        let wait = Duration::from_secs(2);
        let out = stdout.recv_timeout(wait).unwrap_or_default();
        if !status.success() {
            let err = String::from_utf8_lossy(&stderr.recv_timeout(wait).unwrap_or_default()).trim().to_string();
            let tail: String = err.chars().rev().take(500).collect::<Vec<_>>().into_iter().rev().collect();
            return Err(format!(
                "`{command}` が失敗しました（{status}）{}",
                if tail.is_empty() { tail } else { format!(": {tail}") }
            ));
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(command: &str, input: &str, limit: Duration, max: usize) -> Result<String, String> {
        let dir = tempfile::tempdir().unwrap();
        Shell::default().run(dir.path(), command, input, limit, max)
    }

    #[test]
    fn the_input_goes_to_stdin_and_stdout_is_capped() {
        let big = "x".repeat(1024 * 1024);
        assert_eq!(run("wc -c | tr -d ' '", &big, Duration::from_secs(10), 100).unwrap().trim(), "1048576");
        assert_eq!(run("cat", "abcdef", Duration::from_secs(10), 3).unwrap(), "abc", "出力は上限で切る");
    }

    #[test]
    fn failures_and_timeouts_are_reported() {
        let err = run("echo bad >&2; exit 3", "", Duration::from_secs(10), 100).unwrap_err();
        assert!(err.contains("bad"), "{err}");
        let start = Instant::now();
        let err = run("sleep 30 & sleep 30", "", Duration::from_millis(300), 100).unwrap_err();
        assert!(err.contains("停止しました"), "{err}");
        assert!(start.elapsed() < Duration::from_secs(5), "子のプロセスごと止める");
    }
}
