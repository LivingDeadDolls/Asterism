//! エージェントとの会話の受け口（Tauri の Channel）。ウィンドウごとに 1 本で、全セッション分を JSON で流す。
//! 出力は core の Event に載せない（ターミナルと同じ）。

use std::sync::Arc;

use asterism_session::conversations::ConvMessage;
use serde_json::json;
use tauri::{
    State,
    ipc::{Channel, InvokeResponseBody},
};

use crate::state::AppState;

/// 受け口を付ける。まだ行になっていない発言のたまりと、各会話の状態が最初に届く。戻り値の番号で外す。
#[tauri::command]
pub fn agent_attach(state: State<'_, AppState>, channel: Channel) -> u64 {
    state.core.conversations().attach(Arc::new(move |m: &ConvMessage| {
        let v = match m {
            ConvMessage::Row { session, seq, kind, entry } => {
                json!({ "type": "row", "session": session, "seq": seq, "kind": kind, "entry": entry })
            }
            ConvMessage::Chunk { session, kind, text } => {
                json!({ "type": "chunk", "session": session, "kind": kind, "text": text })
            }
            ConvMessage::Status { session, running, exited } => {
                json!({ "type": "status", "session": session, "running": running, "exited": exited })
            }
        };
        // 送れない（ウィンドウが閉じた・読み込み直した）なら、この受け口は外す
        channel.send(InvokeResponseBody::Json(v.to_string())).is_ok()
    }))
}

/// 受け口を外す（会話は止めない）。
#[tauri::command]
pub fn agent_detach(state: State<'_, AppState>, listener: u64) {
    state.core.conversations().detach(listener);
}
