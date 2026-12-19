//! Codex のフックの信頼の印を、Codex 自身に出させる（AGENTS.md）。

mod cache;
mod probe;
mod trust;

use std::{ffi::OsStr, path::Path, sync::Mutex};

/// `hooks`（`-c` に渡すフックの定義）を Codex が確認済みとみなす `-c` の値（`hooks.state=…`）。出せなければ None。
/// `home` は Asterism のホーム（使い捨ての CODEX_HOME と覚えておくファイルを置く）、`path` は codex を探す PATH
pub fn hook_trust(home: &Path, path: Option<&OsStr>, hooks: &str) -> Option<String> {
    // 使い捨ての場所を 1 つにするため、同時に呼ばれても順に動かす（後の呼び出しは覚えたものを使う）
    static LOCK: Mutex<()> = Mutex::new(());
    let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let scratch = home.join("codex-probe");
    let _ = std::fs::remove_dir_all(&scratch);
    let found = derive(home, &scratch, path, hooks);
    let _ = std::fs::remove_dir_all(&scratch);
    found.map(|t| trust::state(&t))
}

fn derive(
    home: &Path,
    scratch: &Path,
    path: Option<&OsStr>,
    hooks: &str,
) -> Option<std::collections::BTreeMap<String, String>> {
    let (codex_home, cwd) = (scratch.join("home"), scratch.join("cwd"));
    std::fs::create_dir_all(&codex_home).ok()?;
    std::fs::create_dir_all(&cwd).ok()?;
    let cwd = cwd.canonicalize().ok()?;
    let at = probe::Scratch { home: &codex_home, cwd: &cwd, path };
    let version = probe::version(&at)?;
    if let Some(trusted) = cache::get(home, &version, hooks) {
        return Some(trusted);
    }
    let trusted = trust::from_listing(&probe::hooks_list(&at, hooks)?);
    if trusted.is_empty() {
        return None;
    }
    if let Err(e) = cache::put(home, &version, hooks, &trusted) {
        eprintln!("asterism: Codex のフックの信頼の印を覚えられません: {e}");
    }
    Some(trusted)
}
