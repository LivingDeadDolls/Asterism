use std::path::{Path, PathBuf};

use base64::{Engine, engine::general_purpose::STANDARD};

/// 自動で探す場所（上から順に最初に見つかったもの）。
const CANDIDATES: [&str; 18] = [
    "favicon.svg",
    "favicon.png",
    "favicon.ico",
    "public/favicon.svg",
    "public/favicon.png",
    "public/favicon.ico",
    "static/favicon.svg",
    "static/favicon.png",
    "static/favicon.ico",
    "app/favicon.ico",
    "src/app/favicon.ico",
    "src/favicon.ico",
    "logo.svg",
    "logo.png",
    "assets/logo.svg",
    "assets/logo.png",
    "docs/logo.svg",
    "docs/logo.png",
];

/// これより大きい画像は使わない（サイドバーに出すだけなので）。
const MAX_BYTES: u64 = 512 * 1024;

/// リポジトリのアイコンを data URL で返す。`configured` があればそれだけを見る（相対パスはリポジトリから）。
pub fn find_icon(root: &Path, configured: Option<&str>) -> Option<String> {
    match configured {
        Some(path) => data_url(&resolve(root, path)),
        None => CANDIDATES.iter().find_map(|c| data_url(&root.join(c))),
    }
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
        assert_eq!(find_icon(root, Some("missing.png")), None, "指定したファイルがなければ自動検出に戻らない");
        assert_eq!(find_icon(root, Some("README.md")), None, "画像以外は使わない");
    }
}
