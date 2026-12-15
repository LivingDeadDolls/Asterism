//! ターミナルの出力の受け口（Tauri の Channel）。出力は core の Event に載せず、付けたウィンドウにだけ送る。

use std::sync::Arc;

use asterism_terminal::terminals::Output;
use serde::Serialize;
use tauri::{State, ipc::Channel};

use crate::state::AppState;

/// 画面に送るもの。出力はバイトのまま（UTF-8 の文字の境目は画面の TextDecoder がつなぐ）。
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum TerminalMessage {
    Data { bytes: Vec<u8> },
    Status { foreground: Option<String> },
    Exit,
}

#[derive(Serialize)]
pub struct Attached {
    listener: u64,
    /// 付ける前までの出力の末尾
    tail: Vec<u8>,
}

/// 受け口を付ける。ターミナルが無ければエラー。
#[tauri::command]
pub fn terminal_attach(
    state: State<'_, AppState>,
    id: String,
    channel: Channel<TerminalMessage>,
) -> Result<Attached, String> {
    let listener = Arc::new(move |o: &Output| {
        let msg = match o {
            Output::Data(d) => TerminalMessage::Data { bytes: d.to_vec() },
            Output::Status { foreground } => TerminalMessage::Status { foreground: foreground.clone() },
            Output::Exit => TerminalMessage::Exit,
        };
        let _ = channel.send(msg);
    });
    let (listener, tail) =
        state.core.terminals().attach(&id, listener).ok_or(format!("ターミナル {id} はありません"))?;
    Ok(Attached { listener, tail })
}

/// 受け口を外す（ターミナルは止めない。止めるのは core の terminal.close）。
#[tauri::command]
pub fn terminal_detach(state: State<'_, AppState>, id: String, listener: u64) {
    state.core.terminals().detach(&id, listener);
}
