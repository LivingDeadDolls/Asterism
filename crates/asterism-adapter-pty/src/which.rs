//! ターミナルから起動できるコマンドか（PATH にあるか）を調べる。
//! Finder から起動したアプリの PATH は最小限（/usr/bin など）なので、ターミナルと同じログインシェルの PATH を使う。

use std::{
    io::Read,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::OnceLock,
    time::{Duration, Instant},
};

const MARK: &str = "__ASTERISM_PATH__";
/// シェルの設定ファイルが重くても、これ以上は待たない
const SHELL_TIMEOUT: Duration = Duration::from_secs(5);

/// names のうち、dirs のどこかに実行できるファイルがあるもの（`/` を含む名前はそのパスを見る）
pub fn find(names: &[String], dirs: &[PathBuf]) -> Vec<String> {
    names
        .iter()
        .filter(|n| {
            if n.contains('/') {
                executable(Path::new(n.as_str()))
            } else {
                !n.is_empty() && dirs.iter().any(|d| executable(&d.join(n.as_str())))
            }
        })
        .cloned()
        .collect()
}

fn executable(p: &Path) -> bool {
    p.metadata().map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
}

/// 探すフォルダ: ログインシェルの PATH と、CLI のインストーラーがよく置く場所。
/// shortcut: 初めて調べたときの PATH を覚えておく。CLI を入れた後に PATH を変えたら、アプリの再起動が要る
pub fn search_dirs() -> &'static [PathBuf] {
    static DIRS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    DIRS.get_or_init(|| {
        let path = login_shell_path().or_else(|| std::env::var("PATH").ok()).unwrap_or_default();
        let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            for d in [".local/bin", ".claude/local", ".npm-global/bin", ".bun/bin", ".cargo/bin"] {
                dirs.push(home.join(d));
            }
        }
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
        dirs
    })
}

/// ログインシェル（対話。.zshrc も読む）の PATH。読めなければ None
fn login_shell_path() -> Option<String> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
    let mut child = Command::new(shell)
        .args(["-l", "-i", "-c", &format!("printf '\\n{MARK}%s\\n' \"$PATH\"")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < SHELL_TIMEOUT => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut out = String::new();
    child.stdout.take()?.read_to_string(&mut out).ok()?;
    out.lines().find_map(|l| l.strip_prefix(MARK)).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_executable_files_in_the_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("claude");
        std::fs::write(&bin, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(dir.path().join("codex"), "not executable").unwrap();
        std::fs::create_dir(dir.path().join("gemini")).unwrap();
        let names = ["claude", "codex", "gemini", ""].map(String::from);
        assert_eq!(find(&names, &[dir.path().to_path_buf()]), ["claude"]);
        let path = bin.display().to_string();
        assert_eq!(find(std::slice::from_ref(&path), &[]), [path], "パスで書いたものはそのパスを見る");
    }
}
