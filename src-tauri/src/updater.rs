//! 自動更新（tauri-plugin-updater）を使うかの判定。`tauri.conf.json` の `plugins.updater` に公開鍵と取りに行く先が
//! 書いてあるときだけ使う（無いあいだはプラグインを入れず、更新を確かめない。エラーにもしない）。手順は docs/release.md。

use serde_json::Value;

/// `plugins.updater` に、空でない `pubkey` と 1 つ以上の `endpoints` があるか
pub fn enabled(config: &tauri::Config) -> bool {
    configured(config.plugins.0.get("updater"))
}

fn configured(updater: Option<&Value>) -> bool {
    let Some(u) = updater else { return false };
    let pubkey = u["pubkey"].as_str().is_some_and(|k| !k.trim().is_empty());
    let endpoints = u["endpoints"].as_array().is_some_and(|e| !e.is_empty());
    pubkey && endpoints
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::configured;

    #[test]
    fn needs_both_pubkey_and_endpoints() {
        let url = "https://example.com/latest.json";
        assert!(!configured(None), "設定が無ければ使わない");
        assert!(!configured(Some(&json!({ "endpoints": [url] }))));
        assert!(!configured(Some(&json!({ "pubkey": " ", "endpoints": [url] }))));
        assert!(!configured(Some(&json!({ "pubkey": "KEY", "endpoints": [] }))));
        assert!(configured(Some(&json!({ "pubkey": "KEY", "endpoints": [url] }))));
    }
}
