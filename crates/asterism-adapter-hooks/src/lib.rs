//! フック（設定 `hooks.on`）を動かす adapter。`run` はワークツリーでシェルのコマンドとして、`webhook` は `curl` で POST する。
//! どれを動かすか（当たり判定）は asterism-config（`Hooks::matching`）。ここは動かすだけ。

use std::{
    fs::OpenOptions,
    io::{Read, Write},
    os::unix::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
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
    wait(child, limit, cmd, true)
}

/// `curl` で JSON を POST する（http・https だけ）。
fn post(url: &str, event: &str, limit: Duration) -> Result<(), String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("Webhook には http:// か https:// の URL を指定してください".into());
    }
    // URL は引数に書かず、自分だけが読める設定ファイル（curl -K）で渡す（引数は ps でほかの利用者にも見え、URL に秘密の文字が入ることがある）。
    // 標準入力は本文で使うので、設定は一時ファイルにする
    let config = UrlConfig::write(url)?;
    let mut child = Command::new("curl")
        .args(["-sS", "-f", "--globoff", "-X", "POST", "-H", "Content-Type: application/json", "--max-time"])
        .arg(limit.as_secs().to_string())
        .args(["--data-binary", "@-", "-K"])
        .arg(&config.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl を起動できません: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(event.as_bytes()).map_err(|e| e.to_string())?;
    }
    // curl のエラー出力には URL 全体が出ることがある（解析エラーなど）ので、webhook では出さない
    wait(child, limit + Duration::from_secs(1), &format!("webhook（{}）", host_of(url)), false)
}

/// `url = "…"` だけを書いた、0600 の curl の設定ファイル。落とすときに消す
struct UrlConfig(PathBuf);

impl UrlConfig {
    fn write(url: &str) -> Result<Self, String> {
        // 改行などは設定の別の行になるので断る。`\` と `"` は curl の設定の引用の決まりで前に `\` を付ける
        if url.chars().any(char::is_control) {
            return Err("Webhook の URL に改行などの制御文字は使えません".into());
        }
        let quoted = url.replace('\\', "\\\\").replace('"', "\\\"");
        static SEQ: AtomicU64 = AtomicU64::new(0);
        // 時刻も入れる（落ちた回の残りと、使い回された pid で名前がぶつからないように）
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let name = format!("asterism-webhook-{}-{nanos}-{seq}.curlrc", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|e| format!("Webhook の設定ファイルを作成できません: {e}"))?;
        let config = Self(path);
        f.write_all(format!("url = \"{quoted}\"\n").as_bytes()).map_err(|e| e.to_string())?;
        Ok(config)
    }
}

impl Drop for UrlConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// URL のホストだけ（エラーに出す。パス・クエリ・ユーザー情報には秘密の文字が入ることがあるので出さない）
fn host_of(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    authority.rsplit_once('@').map_or(authority, |(_, host)| host)
}

/// 標準エラーの残す量（終わりの方。失敗の理由に出す）
const STDERR_KEEP: usize = 8 * 1024;

/// 標準エラーを、動いている間から別のスレッドで読み続ける（パイプがいっぱいになって子が止まらないように）。
/// 終わりの方だけを残し、読み終わったら送る
fn drain_stderr(child: &mut Child) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    if let Some(mut e) = child.stderr.take() {
        thread::spawn(move || {
            let (mut kept, mut chunk) = (Vec::new(), [0u8; 4096]);
            while let Ok(n) = e.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                kept.extend_from_slice(&chunk[..n]);
                if kept.len() > STDERR_KEEP * 2 {
                    kept.drain(..kept.len() - STDERR_KEEP);
                }
            }
            let _ = tx.send(String::from_utf8_lossy(&kept).into_owned());
        });
    }
    rx
}

/// 終わるまで待つ。時間を過ぎたら止めて失敗にする。
/// `show_stderr` が false なら、失敗の理由に標準エラーを添えない（秘密の文字が出ることがあるもの）
fn wait(mut child: Child, limit: Duration, what: &str, show_stderr: bool) -> Result<(), String> {
    let start = Instant::now();
    let stderr = drain_stderr(&mut child);
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => {
                // 子孫がパイプを持ったまま残っていても待ち続けない
                let err = if show_stderr {
                    stderr.recv_timeout(Duration::from_millis(500)).unwrap_or_default()
                } else {
                    String::new()
                };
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
                return Err(format!("{what} が {} 秒で終了しないため停止しました", limit.as_secs()));
            }
            None => thread::sleep(Duration::from_millis(20)),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_host_of_a_webhook_is_shown() {
        assert_eq!(
            super::host_of("https://user:pw@hooks.example.com:8443/T0/B1/secret?token=x"),
            "hooks.example.com:8443"
        );
        assert_eq!(super::host_of("http://example.com"), "example.com");
    }

    #[test]
    fn the_webhook_url_goes_to_a_private_config_file_that_is_removed_afterwards() {
        use std::os::unix::fs::PermissionsExt;
        let c = super::UrlConfig::write(r#"https://example.com/a"b\c"#).unwrap();
        assert_eq!(std::fs::read_to_string(&c.0).unwrap(), "url = \"https://example.com/a\\\"b\\\\c\"\n");
        assert_eq!(std::fs::metadata(&c.0).unwrap().permissions().mode() & 0o777, 0o600);
        let path = c.0.clone();
        drop(c);
        assert!(!path.exists());
        assert!(super::UrlConfig::write("https://example.com/\nupload-file = /etc/passwd").is_err());
    }
}
