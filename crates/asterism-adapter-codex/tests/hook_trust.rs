//! 偽の codex（シェルスクリプト）で、信頼の印を出させる流れを確かめる。

use std::{os::unix::fs::PermissionsExt, path::Path};

use asterism_adapter_codex::hook_trust;

const HOOKS: &str = r#"hooks.SessionStart=[{hooks=[{type="command",command="hook SessionStart",timeout=15}]}]"#;
const HASH: &str = "sha256:34671d9c219a337c82ca9d092d7ee6bbefd43e2f6f3c52885deedca452db3a1d";
const KEY: &str = "/<session-flags>/config.toml:session_start:0:0";

/// `codex` を `bin` に置く。版は `version`、hooks/list の答えは `answer`（1 行の JSON）。呼ばれた引数を `bin/calls` に足す
fn fake_codex(bin: &Path, version: &str, answer: &str) {
    let script = format!(
        "#!/bin/sh\nprintf '%s|%s\\n' \"$CODEX_HOME\" \"$*\" >> '{log}'\n\
         if [ \"$1\" = --version ]; then echo '{version}'; exit 0; fi\n\
         while IFS= read -r line; do case \"$line\" in\n\
         *'\"id\":1'*) echo '{{\"id\":1,\"result\":{{}}}}';;\n\
         *hooks/list*) echo '{{\"method\":\"remoteControl/status/changed\",\"params\":{{}}}}'; echo '{answer}';;\n\
         esac; done\n",
        log = bin.join("calls").display(),
    );
    std::fs::write(bin.join("codex"), script).unwrap();
    std::fs::set_permissions(bin.join("codex"), std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn listing(hash: &str) -> String {
    format!(
        r#"{{"id":2,"result":{{"data":[{{"hooks":[{{"key":"{KEY}","source":"sessionFlags","currentHash":"{hash}"}}]}}]}}}}"#
    )
}

fn calls(bin: &Path) -> Vec<String> {
    std::fs::read_to_string(bin.join("calls")).unwrap_or_default().lines().map(str::to_string).collect()
}

#[test]
fn codex_lists_the_hash_and_it_is_remembered_per_version() {
    let (home, bin) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fake_codex(bin.path(), "codex-cli 1.0.0", &listing(HASH));
    let path = Some(bin.path().as_os_str());
    let expected = format!("hooks.state={{\"{KEY}\"={{trusted_hash=\"{HASH}\"}}}}");

    assert_eq!(hook_trust(home.path(), path, HOOKS).as_deref(), Some(expected.as_str()));
    let first = calls(bin.path());
    assert_eq!(first.len(), 2, "版と app-server: {first:?}");
    let scratch = home.path().join("codex-probe").join("home");
    assert!(
        first.iter().all(|c| c.starts_with(&format!("{}|", scratch.display()))),
        "使い捨ての CODEX_HOME で呼ぶ: {first:?}"
    );
    assert!(first[1].ends_with(&format!("-c features.plugins=false -c {HOOKS} app-server")), "{first:?}");
    assert!(!home.path().join("codex-probe").exists(), "使い捨ての場所は片付ける");

    // 同じ版なら app-server を起動しない（版だけ聞く）
    fake_codex(bin.path(), "codex-cli 1.0.0", &listing("sha256:bad"));
    assert_eq!(hook_trust(home.path(), path, HOOKS).as_deref(), Some(expected.as_str()));
    assert_eq!(calls(bin.path()).len(), 3);

    // 版が変わったら聞き直す（ここでは答えの形が崩れているので出さない）
    fake_codex(bin.path(), "codex-cli 2.0.0", &listing("sha256:bad"));
    assert_eq!(hook_trust(home.path(), path, HOOKS), None);
    assert_eq!(calls(bin.path()).len(), 5);
}

#[test]
fn nothing_when_codex_cannot_answer() {
    let (home, bin) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let path = Some(bin.path().as_os_str());
    assert_eq!(hook_trust(home.path(), path, HOOKS), None, "codex が無い");

    fake_codex(bin.path(), "codex-cli 0.100.0", r#"{"id":2,"error":{"code":-32601,"message":"Method not found"}}"#);
    assert_eq!(hook_trust(home.path(), path, HOOKS), None, "hooks/list を知らない古い Codex");
    // 出せなかったことは覚えない（次に聞いたときに答えられれば出す）
    fake_codex(bin.path(), "codex-cli 0.100.0", &listing(HASH));
    assert!(hook_trust(home.path(), path, HOOKS).is_some());
}

#[test]
fn a_tampered_cache_is_ignored() {
    let (home, bin) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fake_codex(bin.path(), "codex-cli 1.0.0", &listing(HASH));
    let path = Some(bin.path().as_os_str());
    std::fs::write(
        home.path().join("codex-hook-trust.json"),
        serde_json::json!({ format!("codex-cli 1.0.0\t{HOOKS}"): { KEY: "sha256:0\" ; rm -rf ~" } }).to_string(),
    )
    .unwrap();
    assert_eq!(
        hook_trust(home.path(), path, HOOKS),
        Some(format!("hooks.state={{\"{KEY}\"={{trusted_hash=\"{HASH}\"}}}}"))
    );
}
