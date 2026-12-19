use std::{
    fs::OpenOptions,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// これより大きい画像は保存しない（スクリーンショットなら十分）。
const MAX_BYTES: usize = 20 * 1024 * 1024;

/// ターミナルに貼り付けた画像を `dir` に保存し、そのパスを返す（エージェントにパスで渡すため）。
/// 自分だけが読めるファイル（0600）にする。種類は画像の MIME だけを受ける。
pub fn save_pasted_image(dir: &Path, bytes: &[u8], mime: &str) -> Result<PathBuf, String> {
    let ext = match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/tiff" => "tiff",
        _ => return Err(format!("{mime} は画像として保存できません")),
    };
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(format!("画像のサイズが範囲外です（{} バイト）", bytes.len()));
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?;
    let path = dir.join(format!("paste-{}-{:03}.{ext}", now.as_secs(), now.subsec_millis()));
    let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path).map_err(|e| e.to_string())?;
    f.write_all(bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::save_pasted_image;

    #[test]
    fn saves_images_only_and_privately() {
        let dir = tempfile::tempdir().unwrap();
        let path = save_pasted_image(dir.path(), b"\x89PNG", "image/png").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"\x89PNG");
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        assert!(path.extension().is_some_and(|e| e == "png"));
        assert!(save_pasted_image(dir.path(), b"x", "text/plain").is_err());
        assert!(save_pasted_image(dir.path(), b"", "image/png").is_err());
    }
}
