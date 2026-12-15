//! タスクを別ウィンドウで開く（VS Code の「エディターを新しいウィンドウに移動」のような、サイドバーなしのウィンドウ）。
//! ウィンドウはタスクごとに 1 つ。どのタスクを出すかは、読み込み前に `window.__ASTERISM_WINDOW__` で渡す。
//! 閉じたら `task-window-closed`（中身はタスク ID）を全ウィンドウに知らせる。

use tauri::{
    AppHandle, Emitter, LogicalPosition, Manager, TitleBarStyle, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

/// タスク ID からウィンドウのラベルを作る（ラベルに使えない文字があるので 16 進にする）。
fn label(task_id: &str) -> String {
    let hex: String = task_id.bytes().map(|b| format!("{b:02x}")).collect();
    format!("task-{hex}")
}

/// そのタスクのウィンドウを開く。すでにあれば前に出す。
#[tauri::command]
pub async fn task_window_open(app: AppHandle, task_id: String, title: String) -> Result<(), String> {
    if task_window_focus(app.clone(), task_id.clone()).await {
        return Ok(());
    }
    let init = format!("window.__ASTERISM_WINDOW__ = {};", serde_json::json!({ "task": task_id }));
    let window = WebviewWindowBuilder::new(&app, label(&task_id), WebviewUrl::App("index.html".into()))
        .title(title)
        .inner_size(1100.0, 760.0)
        .min_inner_size(720.0, 480.0)
        // メインのウィンドウ（tauri.conf.json）と同じ見た目にそろえる
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(14.0, 22.0))
        .disable_drag_drop_handler()
        .initialization_script(init)
        .build()
        .map_err(|e| format!("ウィンドウを開けません: {e}"))?;
    window.on_window_event(move |e| {
        if let WindowEvent::Destroyed = e {
            let _ = app.emit("task-window-closed", &task_id);
        }
    });
    Ok(())
}

/// そのタスクのウィンドウがあれば前に出して true を返す。
#[tauri::command]
pub async fn task_window_focus(app: AppHandle, task_id: String) -> bool {
    app.get_webview_window(&label(&task_id)).is_some_and(|w| {
        let _ = w.unminimize();
        w.set_focus().is_ok()
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn label_uses_only_safe_characters() {
        assert_eq!(super::label("a/b"), "task-612f62");
        assert!(super::label("リポ.x/タスク").chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    }
}
