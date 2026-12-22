//! 配色テーマのファイル（`<ASTERISM_HOME>/themes/<名前>.toml`）の形。読むのは asterism-adapter-config-fs。

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::model::appearance::ThemeMode;

/// テーマのファイルの中身。
/// ```toml
/// label = "Solarized Dark"
/// mode = "dark"
/// [colors]
/// "--a-bg" = "#002b36"
/// ```
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeBody {
    /// 選ぶときに出す名前。省略するとファイル名
    pub label: Option<String>,
    /// このテーマの明暗。書くと `appearance.theme` より優先する（配色がその明暗のために作られているため）
    pub mode: Option<ThemeMode>,
    /// CSS 変数の値。`appearance.colors` と同じ書き方
    pub colors: BTreeMap<String, String>,
}

/// 読んだテーマ 1 つ。`id` はファイル名（拡張子なし）で、`appearance.color_theme` に書く値。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ThemeFile {
    pub id: String,
    #[serde(flatten)]
    pub body: ThemeBody,
}

impl ThemeFile {
    /// テーマのファイルの文字列を読む。壊れていればその理由。
    pub fn parse(id: &str, text: &str) -> Result<Self, String> {
        let body: ThemeBody = toml::from_str(text).map_err(|e| e.message().to_string())?;
        Ok(Self { id: id.to_string(), body })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_theme_and_rejects_unknown_keys() {
        let t = ThemeFile::parse("sol", "label = 'Sol'\nmode = 'dark'\n[colors]\n'--background' = '#002b36'").unwrap();
        assert_eq!(t.body.label.as_deref(), Some("Sol"));
        assert_eq!(t.body.mode, Some(ThemeMode::Dark));
        assert_eq!(t.body.colors["--background"], "#002b36");
        assert!(ThemeFile::parse("x", "colours = {}").is_err());
    }
}
