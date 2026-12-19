//! 背景画像（`appearance.translucency.image`）を Asterism のホームの `backgrounds/` にコピーし、読む。

use std::{
    fs,
    hash::{DefaultHasher, Hasher},
    path::{Path, PathBuf},
};

use crate::{atomic::atomic_write, paths::ConfigPaths};

/// これより大きい画像は使わない（動く GIF の壁紙でも足りる大きさ）。
pub const MAX_BYTES: u64 = 32 * 1024 * 1024;

/// 画像の種類を中身の先頭の印で決め、拡張子を返す。PNG・JPEG・WebP・GIF のほかは None。
pub fn image_ext(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if head.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        Some("gif")
    } else if head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// コピーした画像の名前。中身から決める（同じ画像を何度選んでも 1 つで済む）。拡張子は中身の種類から付ける。
pub fn stored_name(bytes: &[u8], ext: &str) -> String {
    let mut h = DefaultHasher::new();
    h.write(bytes);
    format!("{:016x}.{ext}", h.finish())
}

/// 設定に書かれた名前を `backgrounds/` の中のパスにする。区切りを含む・隠しファイル・画像の拡張子でない名前は None
/// （リポジトリやタスクの階層の設定からも来るので、ほかの場所のファイルを読ませない）。
pub fn background_path(paths: &ConfigPaths, name: &str) -> Option<PathBuf> {
    let plain = !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\'])
        && Path::new(name).file_name() == Some(name.as_ref());
    let ext = Path::new(name).extension()?.to_str()?;
    (plain && ["png", "jpg", "jpeg", "gif", "webp"].contains(&ext)).then(|| paths.backgrounds_dir().join(name))
}

/// 選んだ画像を `backgrounds/` にコピーし、設定に書く名前を返す。元のファイルを消しても背景は残る。
/// 古い画像は消さない（別の階層や設定プロファイルが同じ画像を使っていることがあるため）。
pub fn import_background(paths: &ConfigPaths, src: &Path) -> Result<String, String> {
    let size = fs::metadata(src).map_err(|e| format!("{} を読み込めません: {e}", src.display()))?.len();
    if size == 0 || size > MAX_BYTES {
        return Err(format!("画像のサイズが範囲外です（{size} バイト。{} MB まで）", MAX_BYTES / 1024 / 1024));
    }
    let bytes = fs::read(src).map_err(|e| format!("{} を読み込めません: {e}", src.display()))?;
    let ext = image_ext(&bytes).ok_or("PNG・JPEG・WebP・GIF の画像ではありません")?;
    let name = stored_name(&bytes, ext);
    let dest = paths.backgrounds_dir().join(&name);
    if !dest.exists() {
        fs::create_dir_all(paths.backgrounds_dir()).map_err(|e| e.to_string())?;
        atomic_write(&dest, &bytes).map_err(|e| e.to_string())?;
    }
    Ok(name)
}

/// 背景画像の中身。名前が正しくない・無い・画像でないときは None。
pub fn read_background(paths: &ConfigPaths, name: &str) -> Option<Vec<u8>> {
    let path = background_path(paths, name)?;
    if fs::metadata(&path).ok()?.len() > MAX_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    image_ext(&bytes).map(|_| bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n rest";

    #[test]
    fn detects_image_kind_from_content() {
        assert_eq!(image_ext(PNG), Some("png"));
        assert_eq!(image_ext(b"\xff\xd8\xff\xe0"), Some("jpg"));
        assert_eq!(image_ext(b"GIF89a..."), Some("gif"));
        assert_eq!(image_ext(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(image_ext(b"RIFF\0\0\0\0WAVE"), None);
        assert_eq!(image_ext(b"<svg"), None);
        assert_eq!(image_ext(b""), None);
    }

    #[test]
    fn names_are_plain_files_inside_backgrounds() {
        let paths = ConfigPaths::new("/h/.asterism");
        assert_eq!(background_path(&paths, "ab12.png"), Some(PathBuf::from("/h/.asterism/backgrounds/ab12.png")));
        for bad in ["../config.toml", "../x.png", "/etc/x.png", "a/b.png", "a\\b.png", ".png", "x.svg", "x", ""] {
            assert_eq!(background_path(&paths, bad), None, "{bad}");
        }
    }

    #[test]
    fn import_copies_by_content_and_ignores_the_source_extension() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(dir.path().join("home"));
        let src = dir.path().join("photo.jpeg");
        fs::write(&src, PNG).unwrap();
        let name = import_background(&paths, &src).unwrap();
        assert!(name.ends_with(".png"), "{name}");
        assert_eq!(import_background(&paths, &src).unwrap(), name, "同じ中身は同じ名前");
        fs::remove_file(&src).unwrap();
        assert_eq!(read_background(&paths, &name).as_deref(), Some(PNG), "元を消しても残る");
        assert_eq!(fs::read_dir(paths.backgrounds_dir()).unwrap().count(), 1);
    }

    #[test]
    fn import_rejects_non_images_and_empty_files() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(dir.path());
        let text = dir.path().join("notes.png");
        fs::write(&text, "not an image").unwrap();
        assert!(import_background(&paths, &text).is_err());
        fs::write(&text, "").unwrap();
        assert!(import_background(&paths, &text).is_err());
        assert!(import_background(&paths, &dir.path().join("missing.png")).is_err());
        assert!(!paths.backgrounds_dir().exists());
    }

    #[test]
    fn read_refuses_files_that_are_not_images() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(dir.path());
        fs::create_dir_all(paths.backgrounds_dir()).unwrap();
        fs::write(paths.backgrounds_dir().join("fake.png"), "text").unwrap();
        assert_eq!(read_background(&paths, "fake.png"), None);
        assert_eq!(read_background(&paths, "missing.png"), None);
    }
}
