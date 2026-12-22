use std::path::{Path, PathBuf};

/// Asterism のホーム（`~/.asterism` か `ASTERISM_HOME`）の中のソケットの名前。
pub const SOCKET_FILE: &str = "asterism.sock";

/// macOS の Unix ソケットのパスの上限（`sun_path` は 104 バイトで、終端の 0 を含む）。
pub const MAX_SOCKET_PATH: usize = 103;

/// ソケットの場所。長すぎて bind できないときは、理由の文を返す。
pub fn socket_path(home: &Path) -> Result<PathBuf, String> {
    let path = home.join(SOCKET_FILE);
    let len = path.as_os_str().len();
    if len > MAX_SOCKET_PATH {
        return Err(format!(
            "ソケットのパスが長すぎます（{len} バイト。上限 {MAX_SOCKET_PATH}）: {}。ASTERISM_HOME を短い場所にしてください",
            path.display()
        ));
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_homes_are_accepted_and_long_ones_explain_why() {
        assert_eq!(socket_path(Path::new("/h")).unwrap(), Path::new("/h/asterism.sock"));
        let long = format!("/{}", "x".repeat(100));
        assert!(socket_path(Path::new(&long)).unwrap_err().contains("長すぎます"));
    }
}
