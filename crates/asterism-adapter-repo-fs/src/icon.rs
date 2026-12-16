use std::path::{Path, PathBuf};

use base64::{Engine, engine::general_purpose::STANDARD};

use crate::github_avatar::github_avatar;

/// リポジトリの中で探すファイル名とフォルダ（ファイル名の順に、どのフォルダにあるかを見る。favicon は logo より先）。
const DIRS: [&str; 7] = ["", "public", "app", "assets", "static", "src/app", "docs"];
const NAMES: [&str; 9] = [
    "favicon.svg",
    "favicon.png",
    "favicon.ico",
    "icon.svg",
    "icon.png",
    "logo.svg",
    "logo.png",
    "apple-touch-icon.png",
    "icon.ico",
];

/// これより大きい画像は使わない（サイドバーに出すだけなので）。
const MAX_BYTES: u64 = 512 * 1024;

/// リポジトリのアイコン。次の順で最初に見つかったもの:
/// 1. 設定 `project.icon`（相対パスはリポジトリから）
/// 2. git の origin（フォークなら upstream）が GitHub なら、持ち主のアバター画像の URL
/// 3. リポジトリの中の画像（data URL）
pub fn find_icon(root: &Path, configured: Option<&str>) -> Option<String> {
    configured
        .and_then(|path| data_url(&resolve(root, path)))
        .or_else(|| github_avatar(root))
        .or_else(|| find_in_repo(root))
}

fn find_in_repo(root: &Path) -> Option<String> {
    NAMES.iter().find_map(|n| DIRS.iter().find_map(|d| data_url(&root.join(d).join(n))))
}

fn resolve(root: &Path, path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_absolute() { p.to_path_buf() } else { root.join(p) }
}

fn data_url(path: &Path) -> Option<String> {
    let mime = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => return None,
    };
    if std::fs::metadata(path).ok()?.len() > MAX_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::find_icon;

    #[test]
    fn configured_wins_then_candidates_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(find_icon(root, None), None);

        std::fs::create_dir_all(root.join("public")).unwrap();
        std::fs::write(root.join("public/favicon.ico"), [0u8, 0, 1, 0]).unwrap();
        std::fs::write(root.join("logo.svg"), "<svg/>").unwrap();
        assert!(find_icon(root, None).unwrap().starts_with("data:image/x-icon;base64,"), "favicon が logo より先");

        assert!(find_icon(root, Some("logo.svg")).unwrap().starts_with("data:image/svg+xml;base64,"));
        assert!(
            find_icon(root, Some("missing.png")).unwrap().starts_with("data:image/x-icon"),
            "指定したファイルが無ければ次を探す"
        );
        assert!(find_icon(root, Some("README.md")).unwrap().starts_with("data:image/x-icon"), "画像以外は使わない");
    }
}
