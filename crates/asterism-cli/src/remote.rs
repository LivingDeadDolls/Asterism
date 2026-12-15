//! 起動中のアプリへ、ソケット（asterism-protocol）でつなぐコマンド。

use std::path::Path;

use asterism_protocol::{
    client::{CallError, call},
    message::{Request, Response},
};
use serde_json::Value;

use crate::exit;

/// 結果を表示し、終了コードを返す。
pub fn run(socket: &Path, request: Request, print: impl FnOnce(Response) -> i32) -> i32 {
    match call(socket, request) {
        Ok(Response::CommandFailed { error }) => {
            eprintln!("asterism: {}", error.message);
            exit::FAILED
        }
        Ok(Response::ProtocolError { message }) => {
            eprintln!("asterism: アプリが要求を受け付けませんでした: {message}");
            exit::FAILED
        }
        Ok(r) => print(r),
        Err(e @ CallError::NotRunning(_)) => {
            eprintln!("asterism: {e}");
            exit::NOT_RUNNING
        }
        Err(e) => {
            eprintln!("asterism: {e}");
            exit::FAILED
        }
    }
}

/// `run` の結果の値を出す（null なら何も出さない）。
pub fn print_value(r: Response) -> i32 {
    if let Response::Ok { value } = r
        && !value.is_null()
    {
        println!("{}", pretty(&value));
    }
    exit::OK
}

/// `commands`: 既定は「ID  名前」の表、`--json` は説明（引数のスキーマを含む）の配列。
pub fn print_commands(json: bool) -> impl FnOnce(Response) -> i32 {
    move |r| {
        let Response::Commands { commands } = r else { return exit::FAILED };
        if json {
            println!("{}", pretty(&serde_json::to_value(&commands).unwrap_or_default()));
        } else {
            let width = commands.iter().map(|c| c.id.len()).max().unwrap_or(0);
            commands.iter().for_each(|c| println!("{:width$}  {}", c.id, c.title));
        }
        exit::OK
    }
}

pub fn print_status(r: Response) -> i32 {
    if let Response::Hello { protocol, .. } = r {
        println!("Asterism は起動しています（protocol {protocol}）");
    }
    exit::OK
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}
