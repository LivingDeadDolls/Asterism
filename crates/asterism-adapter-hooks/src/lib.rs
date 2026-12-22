//! フック（設定 `hooks.on`）を動かす adapter。`run` はワークツリーでシェルのコマンドとして、`webhook` は `curl` で POST する。
//! どれを動かすか（当たり判定）は asterism-config（`Hooks::matching`）。ここは動かすだけ。

use std::{
    io::Write,
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use asterism_config::model::hooks::Hook;

/// 1 つのフックを動かした結果（失敗は理由の文）。
#[derive(Debug, Default, PartialEq)]
pub struct HookReport {
    pub run: Option<Result<(), String>>,
    pub webhook: Option<Result<(), String>>,
}

/// フックを動かす。`event` はイベントの JSON（`run` には環境変数 `ASTERISM_EVENT`、`webhook` には本文で渡す）。
/// どちらも `hook.timeout_secs` で打ち切る。呼ぶ側のスレッドで終わるまで待つ。
pub fn run_hook(hook: &Hook, event: &str, cwd: &Path) -> HookReport {
    let limit = Duration::from_secs(u64::from(hook.timeout_secs.max(1)));
    HookReport {
        run: hook.run.as_deref().map(|cmd| run_command(cmd, event, cwd, limit)),
        webhook: hook.webhook.as_deref().map(|url| post(url, event, limit)),
    }
}

fn run_command(cmd: &str, event: &str, cwd: &Path, limit: Duration) -> Result<(), String> {
    if !cwd.is_dir() {
        return Err(format!("{} はフォルダではありません", cwd.display()));
    }
    let child = Command::new("/bin/sh")
        .args(["-c", cmd])
        .current_dir(cwd)
        .env("ASTERISM_EVENT", event)
        // 自分のプロセスグループで動かし、時間切れのときは子のプロセスも含めて止める
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("フックのコマンドを起動できません: {e}"))?;
    wait(child, limit, cmd)
}

/// `curl` で JSON を POST する（http・https だけ）。
fn post(url: &str, event: &str, limit: Duration) -> Result<(), String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(format!("webhook は http:// か https:// の URL にしてください: {url}"));
    }
    let mut child = Command::new("curl")
        .args(["-sS", "-f", "-X", "POST", "-H", "Content-Type: application/json", "--max-time"])
        .arg(limit.as_secs().to_string())
        .args(["--data-binary", "@-", "--", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl を起動できません: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(event.as_bytes()).map_err(|e| e.to_string())?;
    }
    wait(child, limit + Duration::from_secs(1), url)
}

/// 終わるまで待つ。時間を過ぎたら止めて失敗にする。
fn wait(mut child: Child, limit: Duration, what: &str) -> Result<(), String> {
    let start = Instant::now();
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => {
                let mut err = String::new();
                if let Some(mut e) = child.stderr.take() {
                    let _ = std::io::Read::read_to_string(&mut e, &mut err);
                }
                let tail: String = err.trim().chars().rev().take(500).collect::<Vec<_>>().into_iter().rev().collect();
                return Err(format!(
                    "{what} が失敗しました（{status}）{}",
                    if tail.is_empty() { String::new() } else { format!(": {tail}") }
                ));
            }
            None if start.elapsed() > limit => {
                // SAFETY: killpg はシグナルを送るだけで、メモリには触らない。まだ回収していないので pid は使い回されていない
                unsafe {
                    libc::killpg(child.id() as libc::pid_t, libc::SIGKILL);
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{what} が {} 秒で終わらないので止めました", limit.as_secs()));
            }
            None => thread::sleep(Duration::from_millis(20)),
        }
    }
}
