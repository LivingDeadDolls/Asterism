//! `asterism hook <エージェント> <イベント>`: ターミナルで動くエージェントの TUI のフックから呼ばれる（P9）。
//! stdin（フックの JSON）と、環境変数 `ASTERISM_TERMINAL`・`ASTERISM_CONTEXT`・`ASTERISM_AGENT` を、起動中のアプリ（core のコマンド `agent.hook`）へ渡し、
//! 返ってきた答え（`stdout`）をそのまま出す。アプリが動いていない・失敗した・`WAIT` までに答えないときは、何も出さずに 0 で終える
//! （エージェントを止めない。答えが無ければ、エージェント自身が人に聞く）。

use std::{
    io::{Read, Write},
    path::Path,
    sync::mpsc,
    thread,
    time::Duration,
};

use asterism_protocol::{
    client::call,
    message::{Request, Response},
};
use serde_json::{Value, json};

/// アプリの答えを待つ上限。`agent.hook` は人の答えを待たずにすぐ返すので、固まったアプリでツールの呼び出しごとに待たせない
const WAIT: Duration = Duration::from_secs(3);

pub fn run(socket: Option<&Path>, agent: &str, event: &str) -> i32 {
    let mut stdin = String::new();
    let _ = std::io::stdin().read_to_string(&mut stdin);
    let Some(socket) = socket else { return crate::exit::OK };
    // 起動したプロファイルのキー（画面がタスク作成・割り振りで付ける）があればそれで判定する。起動の承認モードと同じ上書きを読むため
    let profile =
        std::env::var("ASTERISM_AGENT").ok().filter(|a| !a.trim().is_empty()).unwrap_or_else(|| agent.to_string());
    let args = json!({
        "agent": profile,
        // フックを送った TUI（claude・codex）。セッションの記録は、プロファイルのキーではなくこちらで覚える（再開・休止がコマンド名で比べるため）
        "tui": agent,
        "event": event,
        "input": serde_json::from_str::<Value>(&stdin).unwrap_or(Value::Null),
        "terminal": std::env::var("ASTERISM_TERMINAL").ok(),
        "context": std::env::var("ASTERISM_CONTEXT").ok().and_then(|c| serde_json::from_str::<Value>(&c).ok()),
    });
    // つなぐ・読むのどこで固まっても WAIT で諦める（待っているスレッドは、終了とともに消える）
    let (tx, rx) = mpsc::channel();
    let socket = socket.to_path_buf();
    thread::spawn(move || {
        let _ = tx.send(call(&socket, Request::Run { command: "agent.hook".into(), args }));
    });
    if let Ok(Ok(Response::Ok { value })) = rx.recv_timeout(WAIT)
        && let Some(out) = value.get("stdout").and_then(Value::as_str).filter(|s| !s.is_empty())
    {
        // 読む側が閉じていても panic（101）にしない
        let _ = writeln!(std::io::stdout(), "{out}");
    }
    crate::exit::OK
}
