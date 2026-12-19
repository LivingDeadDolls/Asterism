//! メニューバーのアイコン（トレイ。組み立てだけ）: 承認待ちの数を題名に出し、メニューに「Asterism を開く」・承認待ちの
//! エージェント（押すとメインのウィンドウに `tray-focus` を送り、そのタスクのそのタブへ移る）・「終了」を並べる。
//! 設定 appearance.tray（グローバル）で隠せる。数え直すのは、エージェントの状態・会話の承認・設定が変わったときだけ（DESIGN §7）。

use std::{
    sync::{
        Arc, Mutex,
        mpsc::{Sender, channel},
    },
    thread,
};

use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot, paths::ConfigPaths};
use asterism_session::conversations::{ConvMessage, Conversations};
use asterism_terminal::{
    agent::{AgentChange, AgentState},
    terminals::Terminals,
};
use serde_json::json;
use tauri::{
    AppHandle, Emitter, Listener, Manager,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{TrayIcon, TrayIconBuilder},
};

use crate::watcher::CONFIG_CHANGED;

const OPEN: &str = "open";
const QUIT: &str = "quit";
/// 承認待ちのエージェントの項目の ID の頭（`agent:<タスク>\n<パネル>`）
const AGENT: &str = "agent:";
/// メニューに出す承認待ちの上限（それより多ければ数だけ出す）
const MAX_ITEMS: usize = 15;

pub fn start(app: &AppHandle, paths: ConfigPaths, conversations: Arc<Conversations>, terminals: Arc<Terminals>) {
    let mut builder =
        TrayIconBuilder::with_id("main").tooltip("Asterism").on_menu_event(|app, e| on_menu(app, e.id().as_ref()));
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let tray = match builder.build(app) {
        Ok(t) => t,
        Err(e) => return eprintln!("asterism: メニューバーのアイコンを出せません: {e}"),
    };
    let (tx, rx) = channel::<()>();
    signal_on_changes(app, &conversations, &terminals, tx.clone());
    let app = app.clone();
    thread::spawn(move || {
        // 最初の 1 回と、合図のたびに数え直す
        loop {
            refresh(&app, &tray, &paths, &conversations, &terminals);
            if rx.recv().is_err() {
                break;
            }
        }
    });
    let _ = tx.send(());
}

/// 数え直しの合図を送る口を付ける（エージェントの状態・会話の承認と答え・設定のファイル）
fn signal_on_changes(app: &AppHandle, conversations: &Conversations, terminals: &Terminals, tx: Sender<()>) {
    let term = Mutex::new(tx.clone());
    terminals.observe(Arc::new(move |_: &AgentChange| {
        let _ = term.lock().unwrap_or_else(|e| e.into_inner()).send(());
    }));
    // 会話の受け口に付く（agent.status の受け口の数に 1 つ入る。通知のバッジと同じ）
    let conv = Mutex::new(tx.clone());
    conversations.attach(Arc::new(move |m: &ConvMessage| {
        if matches!(m, ConvMessage::Row { kind: "permission" | "resolve", .. } | ConvMessage::Status { .. }) {
            let _ = conv.lock().unwrap_or_else(|e| e.into_inner()).send(());
        }
        true
    }));
    let config = Mutex::new(tx);
    app.listen_any(CONFIG_CHANGED, move |_| {
        let _ = config.lock().unwrap_or_else(|e| e.into_inner()).send(());
    });
}

fn refresh(
    app: &AppHandle,
    tray: &TrayIcon,
    paths: &ConfigPaths,
    conversations: &Conversations,
    terminals: &Terminals,
) {
    let show = load_snapshot(paths, &ConfigContext::default()).config.appearance.tray;
    let _ = tray.set_visible(show);
    if !show {
        return;
    }
    let mut waiting: Vec<(String, String)> = terminals
        .list()
        .into_iter()
        .filter_map(|t| match t.agent {
            Some(AgentState::Waiting { message }) => {
                Some((item_id(&t.task, Some(&t.panel)), label(&t.task, message.as_deref())))
            }
            _ => None,
        })
        .collect();
    // 会話（チャットのタブ）の承認待ち。セッションはタスクの ID
    waiting.extend(
        conversations
            .pending_list()
            .into_iter()
            .map(|p| (item_id(&p.session, None), label(&p.session, p.ask.title.as_deref()))),
    );
    let n = waiting.len();
    let _ = tray.set_title(if n > 0 { Some(n.to_string()) } else { None });
    let _ =
        tray.set_tooltip(Some(if n > 0 { format!("Asterism（承認待ち {n} 件）") } else { "Asterism".into() }));
    match menu(app, &waiting) {
        Ok(m) => {
            let _ = tray.set_menu(Some(m));
        }
        Err(e) => eprintln!("asterism: メニューバーのメニューを作れません: {e}"),
    }
}

fn menu(app: &AppHandle, waiting: &[(String, String)]) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    menu.append(&MenuItem::with_id(app, OPEN, "Asterism を開く", true, None::<&str>)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    if waiting.is_empty() {
        menu.append(&MenuItem::new(app, "承認待ちはありません", false, None::<&str>)?)?;
    } else {
        menu.append(&MenuItem::new(app, format!("承認待ち（{} 件）", waiting.len()), false, None::<&str>)?)?;
        for (id, text) in waiting.iter().take(MAX_ITEMS) {
            menu.append(&MenuItem::with_id(app, id.as_str(), text, true, None::<&str>)?)?;
        }
        if waiting.len() > MAX_ITEMS {
            menu.append(&MenuItem::new(app, format!("ほか {} 件", waiting.len() - MAX_ITEMS), false, None::<&str>)?)?;
        }
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, QUIT, "Asterism を終了", true, None::<&str>)?)?;
    Ok(menu)
}

fn on_menu(app: &AppHandle, id: &str) {
    match id {
        QUIT => app.exit(0),
        OPEN => show_main(app),
        _ => {
            if let Some((task, panel)) = parse_item_id(id) {
                show_main(app);
                let _ = app.emit("tray-focus", json!({ "task": task, "panel": panel }));
            }
        }
    }
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn item_id(task: &str, panel: Option<&str>) -> String {
    format!("{AGENT}{task}\n{}", panel.unwrap_or(""))
}

fn parse_item_id(id: &str) -> Option<(&str, Option<&str>)> {
    let (task, panel) = id.strip_prefix(AGENT)?.split_once('\n')?;
    Some((task, Some(panel).filter(|p| !p.is_empty())))
}

/// メニューの 1 行（`タスク: 何の承認か`。長ければ切る）
fn label(task: &str, what: Option<&str>) -> String {
    let text = format!("{task}: {}", what.unwrap_or("承認待ち"));
    match text.char_indices().nth(60) {
        Some((i, _)) => format!("{}…", &text[..i]),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_id_round_trips_task_and_panel() {
        assert_eq!(
            parse_item_id(&item_id("web-app/fix", Some("terminal-2"))),
            Some(("web-app/fix", Some("terminal-2")))
        );
        assert_eq!(parse_item_id(&item_id("web-app/fix", None)), Some(("web-app/fix", None)));
        assert_eq!(parse_item_id(OPEN), None);
    }

    #[test]
    fn label_is_short() {
        assert_eq!(label("web-app/a", None), "web-app/a: 承認待ち");
        assert_eq!(label("web-app/a", Some("Edit README.md")), "web-app/a: Edit README.md");
        let long = label("web-app/a", Some(&"あ".repeat(100)));
        assert_eq!(long.chars().count(), 61);
        assert!(long.ends_with('…'));
    }
}
