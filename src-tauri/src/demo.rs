//! モック用のデモリポジトリ。本物のリポジトリ管理ができたら消す。

use std::{io, path::PathBuf};

use asterism_adapter_config_fs::{atomic::atomic_write, paths::ConfigPaths, seed::seed_if_missing};

pub const REPOS: [&str; 2] = ["web-app", "cli-tool"];

/// アイコンの自動検出を試すための favicon（web-app だけに置く）
const DEMO_FAVICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#3b82f6"/><path d="M9 11h14M9 16h14M9 21h9" stroke="#fff" stroke-width="2.5" stroke-linecap="round"/></svg>"##;

pub fn root(paths: &ConfigPaths, name: &str) -> PathBuf {
    paths.home.join("demo").join(name)
}

/// グローバル設定とデモリポジトリのファイルを、なければ作る。
pub fn seed(paths: &ConfigPaths) -> io::Result<()> {
    seed_if_missing(&paths.global(), false)?;
    let web = root(paths, REPOS[0]);
    seed_if_missing(&web.join(".asterism.toml"), true)?;
    let favicon = web.join("public/favicon.svg");
    if !favicon.exists() {
        atomic_write(&favicon, DEMO_FAVICON)?;
    }
    // git の表示を試せるよう、web-app だけを git のリポジトリにする（cli-tool は git なしのまま）
    if !web.join(".git").exists() {
        let _ = std::process::Command::new("git").arg("init").arg("-q").arg(&web).status();
    }
    std::fs::create_dir_all(root(paths, REPOS[1]))
}
