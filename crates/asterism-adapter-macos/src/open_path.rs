use std::{path::Path, process::Command};

/// ファイルを既定のテキストエディタで開く（`open -t`。既定のアプリだと実行ファイルが Terminal.app で動くため）。
/// フォルダは Finder で開く（`open`）。`reveal` なら Finder で選んだ状態で出す（`open -R`）。
/// 絶対パスで、あるものだけ（`-` で始まる文字を `open` のオプションと読ませないため）。
pub fn open_path(path: &Path, reveal: bool) -> Result<(), String> {
    check(path)?;
    let mut cmd = Command::new("open");
    if reveal {
        cmd.arg("-R");
    } else if !path.is_dir() {
        cmd.arg("-t");
    }
    let status = cmd.arg(path).status().map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| format!("{} を開けません", path.display()))
}

fn check(path: &Path) -> Result<(), String> {
    if !path.is_absolute() {
        return Err(format!("絶対パスではありません: {}", path.display()));
    }
    path.symlink_metadata().map(drop).map_err(|_| format!("見つかりません: {}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::check;

    #[test]
    fn only_existing_absolute_paths() {
        let dir = tempfile::tempdir().unwrap();
        assert!(check(dir.path()).is_ok());
        assert!(check(&dir.path().join("missing")).is_err());
        assert!(check(Path::new("-a")).is_err());
        assert!(check(Path::new("relative/x")).is_err());
    }
}
