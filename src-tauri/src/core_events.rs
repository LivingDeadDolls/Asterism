//! core のイベントを、全ウィンドウに `core-event` として配る（各ウィンドウの store が写しを取り直す）。

use std::sync::Arc;

use asterism_core::core::Core;
use asterism_kernel::event::Event;
use tauri::{AppHandle, Emitter};

pub fn forward(app: AppHandle, core: &Core) {
    core.subscribe(Arc::new(move |e: &Event| {
        let _ = app.emit("core-event", e);
    }));
}
