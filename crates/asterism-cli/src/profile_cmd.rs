//! `config profile`: 設定プロファイルの一覧・切り替え・書き出し・リポジトリへの結び付け（アプリなしで動く）。

use asterism_adapter_config_fs::{
    paths::ConfigPaths,
    profiles::{bind_repo, current_profile, export_profile, list_profiles, profile_file, use_profile},
};

use crate::{
    args::{ProfileCmd, Scope},
    config_cmd::{context, unknown_profile},
    exit,
};

pub fn run(paths: &ConfigPaths, cmd: &ProfileCmd, scope: &Scope) -> i32 {
    if let Some(code) = unknown_profile(paths, scope) {
        return code;
    }
    let done = |r: std::io::Result<()>| match r {
        Ok(()) => exit::OK,
        Err(e) => {
            eprintln!("asterism: {e}");
            exit::FAILED
        }
    };
    match cmd {
        ProfileCmd::List => {
            let current = current_profile(paths, &context(scope));
            for name in list_profiles(paths) {
                let mark = if name == current { "*" } else { " " };
                println!("{mark} {name}\t{}", profile_file(paths, &name).display());
            }
            exit::OK
        }
        ProfileCmd::Use(name) => done(use_profile(paths, name)),
        ProfileCmd::Export(name) => match export_profile(paths, name) {
            Ok(text) => {
                print!("{text}");
                exit::OK
            }
            Err(e) => {
                eprintln!("asterism: {e}");
                exit::FAILED
            }
        },
        ProfileCmd::Bind(name) => {
            let Some(repo) = scope.repo.as_ref().map(|r| r.to_string_lossy().into_owned()) else { return exit::USAGE };
            done(bind_repo(paths, &repo, name.as_deref()))
        }
    }
}
