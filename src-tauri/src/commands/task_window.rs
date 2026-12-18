//! タスクを別ウィンドウで開く（VS Code の「エディターを新しいウィンドウに移動」のような、サイドバーなしのウィンドウ）。
//! ウィンドウはタスクごとに 1 つ。どのタスクを出すかは、読み込み前に `window.__ASTERISM_WINDOW__` で渡す。
//! 閉じたら `task-window-closed`（中身はタスク ID）を全ウィンドウに知らせる。

use std::sync::Mutex;

use asterism_core::core::Core;
use serde_json::json;
use tauri::{
    AppHandle, Emitter, LogicalPosition, Manager, TitleBarStyle, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

use crate::state::AppState;

/// 別ウィンドウの最後の大きさ（論理ピクセル）を覚えておく、core の状態のキー（PLAN §3「最後の大きさを覚える」）。
/// shortcut: タブの配置の保存先（layout.*）を借りている。画面の状態が増えたら専用の表と口にする
const SIZE_KEY: &str = "@window/task";
const DEFAULT_SIZE: (f64, f64) = (1100.0, 760.0);

fn last_size(core: &Core) -> (f64, f64) {
    let saved = core.run("layout.list", json!({})).ok().and_then(|all| all.get(SIZE_KEY).cloned());
    let dim = |k: &str| saved.as_ref().and_then(|v| v.get(k)).and_then(|v| v.as_f64()).filter(|v| *v >= 200.0);
    match (dim("width"), dim("height")) {
        (Some(w), Some(h)) => (w, h),
        _ => DEFAULT_SIZE,
    }
}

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
    let core = app.state::<AppState>().core.clone();
    let (width, height) = last_size(&core);
    let window = WebviewWindowBuilder::new(&app, label(&task_id), WebviewUrl::App("index.html".into()))
        .title(title)
        .inner_size(width, height)
        .min_inner_size(720.0, 480.0)
        // メインのウィンドウ（tauri.conf.json）と同じ見た目にそろえる
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(14.0, 22.0))
        .disable_drag_drop_handler()
        // 半透明（appearance.translucency）をウィンドウを開き直さずに切り替えるため、いつも透明で作る。オフのときは画面が不透明に塗る
        .transparent(true)
        .initialization_script(init)
        .build()
        .map_err(|e| format!("ウィンドウを開けません: {e}"))?;
    // 大きさを変えるたびに覚え、閉じたときに 1 回だけ保存する（次に開く別ウィンドウの大きさ）。保存の失敗は開く・閉じるに影響させない
    let (w, latest) = (window.clone(), Mutex::new(None::<(f64, f64)>));
    window.on_window_event(move |e| match e {
        WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
            let logical = size.to_logical::<f64>(w.scale_factor().unwrap_or(1.0));
            *latest.lock().unwrap_or_else(|e| e.into_inner()) = Some((logical.width, logical.height));
        }
        WindowEvent::Destroyed => {
            if let Some((width, height)) = *latest.lock().unwrap_or_else(|e| e.into_inner()) {
                let layout = json!({ "width": width, "height": height });
                let _ = core.run("layout.save", json!({ "key": SIZE_KEY, "layout": layout }));
            }
            let _ = app.emit("task-window-closed", &task_id);
        }
        _ => {}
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
    use asterism_core::core::Core;
    use serde_json::json;

    use super::{DEFAULT_SIZE, SIZE_KEY, last_size};

    #[test]
    fn last_size_reads_the_saved_size_and_falls_back_to_the_default() {
        let core = Core::new();
        assert_eq!(last_size(&core), DEFAULT_SIZE);
        let save = |layout| core.run("layout.save", json!({ "key": SIZE_KEY, "layout": layout })).unwrap();
        save(json!({ "width": 900.0, "height": 600.0 }));
        assert_eq!(last_size(&core), (900.0, 600.0));
        save(json!({ "width": 10.0, "height": 600.0 }));
        assert_eq!(last_size(&core), DEFAULT_SIZE, "小さすぎる大きさは使わない");
    }

    #[test]
    fn label_uses_only_safe_characters() {
        assert_eq!(super::label("a/b"), "task-612f62");
        assert!(super::label("リポ.x/タスク").chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    }
}
