//! モック用のデモリポジトリ。本物のリポジトリ管理ができたら消す。

use std::{io, path::PathBuf};

use asterism_config_fs::{paths::ConfigPaths, seed::seed_if_missing};

pub const REPOS: [&str; 2] = ["web-app", "cli-tool"];

pub fn root(paths: &ConfigPaths, name: &str) -> PathBuf {
    paths.home.join("demo").join(name)
}

/// グローバル設定とデモリポジトリの `.asterism.toml` を、なければ作る。
pub fn seed(paths: &ConfigPaths) -> io::Result<()> {
    seed_if_missing(&paths.global(), false)?;
    seed_if_missing(&root(paths, REPOS[0]).join(".asterism.toml"), true)?;
    std::fs::create_dir_all(root(paths, REPOS[1]))
}
