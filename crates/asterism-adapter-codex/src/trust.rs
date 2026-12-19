//! `hooks/list` の答えから信頼の印を拾い、`-c hooks.state=…` の値にする。

use std::collections::BTreeMap;

use serde_json::Value;

/// 起動の引数（`-c`）で渡したフックのキー → そのハッシュ。
/// 使い捨ての CODEX_HOME なので、起動の引数で渡したフック（source が sessionFlags）は Asterism のものだけ
pub fn from_listing(result: &Value) -> BTreeMap<String, String> {
    let hooks =
        result["data"].as_array().into_iter().flatten().flat_map(|d| d["hooks"].as_array().into_iter().flatten());
    hooks
        .filter(|h| h["source"] == "sessionFlags")
        .filter_map(|h| Some((h["key"].as_str()?.to_string(), h["currentHash"].as_str()?.to_string())))
        .filter(|(key, hash)| valid(key, hash))
        .collect()
}

/// コマンド行に入れてよい形か（キーは TOML の基本文字列に入れるので `"`・`\`・制御文字を断る）
pub fn valid(key: &str, hash: &str) -> bool {
    let hex = hash.strip_prefix("sha256:").unwrap_or_default();
    !key.is_empty()
        && !key.chars().any(|c| c == '"' || c == '\\' || c.is_control())
        && hex.len() == 64
        && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `hooks.state={"<キー>"={trusted_hash="<ハッシュ>"}, …}`
pub fn state(trusted: &BTreeMap<String, String>) -> String {
    let entries: Vec<String> =
        trusted.iter().map(|(key, hash)| format!("\"{key}\"={{trusted_hash=\"{hash}\"}}")).collect();
    format!("hooks.state={{{}}}", entries.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "sha256:34671d9c219a337c82ca9d092d7ee6bbefd43e2f6f3c52885deedca452db3a1d";

    #[test]
    fn picks_only_the_hooks_given_on_the_command_line_with_a_well_formed_hash() {
        let result = serde_json::json!({ "data": [{ "hooks": [
            { "key": "/<session-flags>/config.toml:session_start:0:0", "source": "sessionFlags", "currentHash": HASH },
            { "key": "/x/hooks.json:stop:0:0", "source": "user", "currentHash": HASH },
            { "key": "/<session-flags>/config.toml:stop:0:0", "source": "sessionFlags", "currentHash": "sha256:XYZ" },
            { "key": "/<session-flags>/a\"b:0:0", "source": "sessionFlags", "currentHash": HASH },
        ]}]});
        let trusted = from_listing(&result);
        assert_eq!(
            state(&trusted),
            format!("hooks.state={{\"/<session-flags>/config.toml:session_start:0:0\"={{trusted_hash=\"{HASH}\"}}}}")
        );
    }

    #[test]
    fn nothing_when_codex_lists_no_hooks() {
        assert!(from_listing(&serde_json::json!({ "data": [] })).is_empty());
        assert!(from_listing(&serde_json::json!({})).is_empty());
    }
}
