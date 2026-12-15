//! ターミナルの出力の受け口（Tauri の Channel）。出力は core の Event に載せず、付けたウィンドウにだけ送る。
//! 出力は生のバイト（JavaScript では ArrayBuffer）で送る（数値の配列の JSON にすると 4 倍近くに膨らむため）。
//! 前面のコマンドと終了は JSON で送る。

use std::sync::Arc;

use asterism_terminal::terminals::Output;
use serde::Serialize;
use serde_json::json;
use tauri::{
    State,
    ipc::{Channel, InvokeResponseBody},
};

use crate::state::AppState;

#[derive(Serialize)]
pub struct Attached {
    listener: u64,
    /// 今の前面のコマンド（busy の写しの初期値）
    foreground: Option<String>,
}

/// 受け口を付ける。付ける前までの出力の末尾は、同じ Channel で最初に送る。ターミナルが無ければエラー。
#[tauri::command]
pub fn terminal_attach(state: State<'_, AppState>, id: String, channel: Channel) -> Result<Attached, String> {
    let out = channel.clone();
    let listener = Arc::new(move |o: &Output| {
        let body = match o {
            Output::Data(d) => InvokeResponseBody::Raw(d.to_vec()),
            Output::Status { foreground } => {
                InvokeResponseBody::Json(json!({ "kind": "status", "foreground": foreground }).to_string())
            }
            Output::Exit => InvokeResponseBody::Json(json!({ "kind": "exit" }).to_string()),
        };
        // 送れない（ウィンドウが閉じた・読み込み直した）なら、この受け口は外す
        out.send(body).is_ok()
    });
    let a = state.core.terminals().attach(&id, listener).ok_or(format!("ターミナル {id} はありません"))?;
    if !a.tail.is_empty() {
        let _ = channel.send(InvokeResponseBody::Raw(a.tail));
    }
    Ok(Attached { listener: a.listener, foreground: a.foreground })
}

/// 受け口を外す（ターミナルは止めない。止めるのは core の terminal.close）。
#[tauri::command]
pub fn terminal_detach(state: State<'_, AppState>, id: String, listener: u64) {
    state.core.terminals().detach(&id, listener);
}
