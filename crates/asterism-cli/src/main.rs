//! `asterism` コマンド。起動中のアプリへはソケット（asterism-protocol）でつなぐ。
//! 設定の読み書き・検証・スキーマの出力はアプリなしで動く。ADE の中身も core の中身も知らない（DESIGN §3.2 の 6）。

mod args;
mod config_cmd;
mod exit;
mod hook_cmd;
mod profile_cmd;
mod remote;
mod secret_cmd;
mod usage;

use asterism_adapter_config_fs::paths::ConfigPaths;
use asterism_protocol::{
    message::{Request, Response, VERSION},
    socket_path::socket_path,
};

use crate::args::Cli;

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(run(&argv));
}

fn run(argv: &[String]) -> i32 {
    let cli = match args::parse(argv) {
        Ok(c) => c,
        Err(args::UsageError(m)) => {
            eprintln!("asterism: {m}\n\n{}", usage::USAGE);
            return exit::USAGE;
        }
    };
    // hook は HOME が無くても 0 で終える（2 は、Claude Code が PreToolUse の拒否として扱う）。シグナルの扱いも変えない
    if let Cli::Hook { agent, event } = &cli {
        let socket = ConfigPaths::from_env().and_then(|p| socket_path(&p.home).ok());
        return hook_cmd::run(socket.as_deref(), agent, event);
    }
    // 出力を途中で閉じられたら（`| head` など）、panic（終了コード 101）せずにほかのコマンドと同じくシグナルで終える
    // SAFETY: スレッドを立てる前に、SIGPIPE の扱いを既定に戻すだけ
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    // help・version は HOME が無くても動かす
    match &cli {
        Cli::Help => {
            print!("{}", usage::USAGE);
            return exit::OK;
        }
        Cli::Version => {
            println!("asterism {}（protocol {VERSION}）", env!("CARGO_PKG_VERSION"));
            return exit::OK;
        }
        // キーチェーンはアプリにも設定の場所にも頼らない
        Cli::SecretExec { program, args } => return secret_cmd::exec(program, args),
        Cli::SecretSet { name } => return secret_cmd::set(name),
        _ => {}
    }
    let Some(paths) = ConfigPaths::from_env() else {
        eprintln!("asterism: HOME か ASTERISM_HOME が必要です");
        return exit::USAGE;
    };
    match cli {
        Cli::Help | Cli::Version | Cli::Hook { .. } | Cli::SecretExec { .. } | Cli::SecretSet { .. } => exit::OK,
        Cli::Status => remote(&paths, Request::Hello, remote::print_status),
        Cli::Commands { json } => remote(&paths, Request::Commands, remote::print_commands(json)),
        Cli::Run { command, args } => remote(&paths, Request::Run { command, args }, remote::print_value),
        Cli::ConfigGet { key, scope } => config_cmd::get(&paths, &key, &scope),
        Cli::ConfigSet { key, value, layer, scope } => config_cmd::set(&paths, &key, value.as_ref(), layer, &scope),
        Cli::ConfigValidate { scope } => config_cmd::validate(&paths, &scope),
        Cli::ConfigSchema => config_cmd::schema(),
        Cli::ConfigProfile { cmd, scope } => profile_cmd::run(&paths, &cmd, &scope),
    }
}

/// 起動中のアプリにつなぐ。ソケットの場所を決められないときも「起動していない」として扱う。
fn remote(paths: &ConfigPaths, request: Request, print: impl FnOnce(Response) -> i32) -> i32 {
    match socket_path(&paths.home) {
        Ok(path) => remote::run(&path, request, print),
        Err(m) => {
            eprintln!("asterism: {m}");
            exit::NOT_RUNNING
        }
    }
}
