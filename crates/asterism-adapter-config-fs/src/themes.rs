//! 配色テーマのファイルとユーザー CSS を読む。

use std::{
    fs,
    path::{Path, PathBuf},
};

use asterism_config::{theme::ThemeFile, warning::ConfigWarning};

use crate::paths::ConfigPaths;

/// `themes/` の `*.toml` を名前の順に読む。読めないファイルは飛ばして警告にする。フォルダが無ければ空。
pub fn list_themes(paths: &ConfigPaths) -> (Vec<ThemeFile>, Vec<ConfigWarning>) {
    let mut files: Vec<PathBuf> = fs::read_dir(paths.themes_dir())
        .map(|dir| dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect())
        .unwrap_or_default();
    files.sort();
    let mut themes = vec![];
    let mut warnings = vec![];
    for file in files {
        let id = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let parsed = fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|text| ThemeFile::parse(&id, &text));
        match parsed {
            Ok(t) => themes.push(t),
            Err(message) => warnings.push(ConfigWarning { layer: None, path: format!("themes/{id}.toml"), message }),
        }
    }
    (themes, warnings)
}

/// `appearance.custom_css` のパスを決める。`~/` はホーム、相対パスは ASTERISM_HOME から。拡張子が .css でなければ None。
pub fn custom_css_path(paths: &ConfigPaths, setting: &str, user_home: Option<&Path>) -> Option<PathBuf> {
    let path = match setting.strip_prefix("~/") {
        Some(rest) => user_home?.join(rest),
        None if Path::new(setting).is_absolute() => PathBuf::from(setting),
        None => paths.home.join(setting),
    };
    // 設定に書いたパスの中身を画面に入れるので、CSS のファイルに限る
    path.extension().is_some_and(|e| e == "css").then_some(path)
}

/// ユーザー CSS の中身。読めなければ None。
pub fn read_custom_css(paths: &ConfigPaths, setting: &str) -> Option<String> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    fs::read_to_string(custom_css_path(paths, setting, home.as_deref())?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_themes_in_name_order_and_skips_broken_ones() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(dir.path());
        assert!(list_themes(&paths).0.is_empty(), "フォルダが無ければ空");
        fs::create_dir_all(paths.themes_dir()).unwrap();
        fs::write(paths.themes_dir().join("b.toml"), "[colors]\n'--background' = '#000'").unwrap();
        fs::write(paths.themes_dir().join("a.toml"), "label = 'A'").unwrap();
        fs::write(paths.themes_dir().join("broken.toml"), "colours = 1").unwrap();
        fs::write(paths.themes_dir().join("notes.txt"), "x").unwrap();
        let (themes, warnings) = list_themes(&paths);
        assert_eq!(themes.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].path, "themes/broken.toml");
    }

    #[test]
    fn custom_css_is_resolved_from_home_and_limited_to_css_files() {
        let paths = ConfigPaths::new("/h/.asterism");
        let user = Path::new("/h");
        assert_eq!(custom_css_path(&paths, "user.css", Some(user)), Some(PathBuf::from("/h/.asterism/user.css")));
        assert_eq!(custom_css_path(&paths, "~/x/a.css", Some(user)), Some(PathBuf::from("/h/x/a.css")));
        assert_eq!(custom_css_path(&paths, "/etc/a.css", Some(user)), Some(PathBuf::from("/etc/a.css")));
        assert_eq!(custom_css_path(&paths, "~/.ssh/id_rsa", Some(user)), None);
    }
}
