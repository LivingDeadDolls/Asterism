//! `asterism hook <エージェント> <イベント>`: ターミナルで動くエージェントの TUI のフックから呼ばれる（P9）。
//! stdin（フックの JSON）と、環境変数 `ASTERISM_TERMINAL`・`ASTERISM_CONTEXT`・`ASTERISM_AGENT` を、起動中のアプリ（core のコマンド `agent.hook`）へ渡し、
//! 返ってきた答え（`stdout`）をそのまま出す。アプリが動いていない・失敗したときは何も出さずに 0 で終える（時間がかかったときは Claude Code の timeout で打ち切られる）
//! （エージェントを止めない。答えが無ければ、エージェント自身が人に聞く）。

use std::{io::Read, path::Path};

use asterism_protocol::{
    client::call,
    message::{Request, Response},
};
use serde_json::{Value, json};

pub fn run(socket: Option<&Path>, agent: &str, event: &str) -> i32 {
    let mut stdin = String::new();
    let _ = std::io::stdin().read_to_string(&mut stdin);
    let Some(socket) = socket else { return crate::exit::OK };
    // 起動したプロファイルのキー（画面がタスク作成・割り振りで付ける）があればそれで判定する。起動の承認モードと同じ上書きを読むため
    let agent =
        std::env::var("ASTERISM_AGENT").ok().filter(|a| !a.trim().is_empty()).unwrap_or_else(|| agent.to_string());
    let args = json!({
        "agent": agent,
        "event": event,
        "input": serde_json::from_str::<Value>(&stdin).unwrap_or(Value::Null),
        "terminal": std::env::var("ASTERISM_TERMINAL").ok(),
        "context": std::env::var("ASTERISM_CONTEXT").ok().and_then(|c| serde_json::from_str::<Value>(&c).ok()),
    });
    if let Ok(Response::Ok { value }) = call(socket, Request::Run { command: "agent.hook".into(), args })
        && let Some(out) = value.get("stdout").and_then(Value::as_str).filter(|s| !s.is_empty())
    {
        println!("{out}");
    }
    crate::exit::OK
}
