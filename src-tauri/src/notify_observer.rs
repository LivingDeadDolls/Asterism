//! 会話で起きたことを、設定の通知（`notifications.rules`）のとおりに知らせる（組み立てだけ。どれを出すかは asterism-config の
//! `Notifications::deliveries`）。OS の通知は tauri-plugin-notification、音は `afplay`、Dock のバッジは承認待ちの数。

use std::{
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot, paths::ConfigPaths};
use asterism_approval::matcher::text_matches;
use asterism_config::model::notifications::{AgentEvent, Delivery};
use asterism_session::conversations::{Conversations, Happening, Observer};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

pub fn observer(app: AppHandle, paths: ConfigPaths, conversations: Arc<Conversations>) -> Observer {
    let badge_on = Arc::new(AtomicBool::new(false));
    keep_badge(app.clone(), conversations, badge_on.clone());
    Arc::new(move |what: Happening, session: &str, context: &Value, detail: &Value| {
        // 別のスレッドで出す（ウィンドウが前面かを聞くのはメインスレッドを待つので、エージェントのスレッドで待たない）
        let (app, paths, badge_on) = (app.clone(), paths.clone(), badge_on.clone());
        let (session, context, detail) = (session.to_string(), context.clone(), detail.clone());
        thread::spawn(move || {
            let ctx: ConfigContext = serde_json::from_value(context).unwrap_or_default();
            let event = match what {
                Happening::ApprovalRequested => AgentEvent::ApprovalRequested,
                Happening::TurnFinished => AgentEvent::TurnFinished,
                Happening::Error => AgentEvent::Error,
            };
            let config = load_snapshot(&paths, &ctx).config;
            // 設定 approval.notify_on_request を切っていれば、承認待ちでは知らせない
            if what == Happening::ApprovalRequested && !config.approval.notify_on_request {
                return;
            }
            let (agent, repo) = (ctx.agent.clone().unwrap_or_default(), ctx.repo_name.clone().unwrap_or_default());
            let focused = app.webview_windows().values().any(|w| w.is_focused().unwrap_or(false));
            for d in config.notifications.deliveries(event, &agent, &repo, focused, &text_matches) {
                match d {
                    Delivery::System => {
                        let body = message(what, &session, &detail);
                        if let Err(e) = app.notification().builder().title("Asterism").body(body).show() {
                            eprintln!("asterism: 通知を出せません: {e}");
                        }
                    }
                    Delivery::Sound(name) => play(name),
                    Delivery::Badge => badge_on.store(true, Ordering::SeqCst),
                }
            }
        });
    })
}

fn message(what: Happening, session: &str, detail: &Value) -> String {
    match what {
        Happening::ApprovalRequested => {
            let title = detail["request"]["title"].as_str().unwrap_or("権限の要求");
            format!("{session} が承認を待っています: {title}")
        }
        Happening::TurnFinished => format!("{session} のターンが終わりました"),
        Happening::Error => format!("{session} でエラー: {}", detail["message"].as_str().unwrap_or("")),
    }
}

/// 音を鳴らす（ファイルパスか macOS のサウンド名。無ければ Glass）。待たない。
fn play(name: Option<String>) {
    let name = name.unwrap_or_else(|| "Glass".into());
    let file = if name.contains('/') { name } else { format!("/System/Library/Sounds/{name}.aiff") };
    if let Err(e) =
        Command::new("afplay").arg(file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
    {
        eprintln!("asterism: 音を鳴らせません: {e}");
    }
}

/// バッジを出したら、承認待ちの数に合わせ続ける（答えて 0 になったら消す）。
fn keep_badge(app: AppHandle, conversations: Arc<Conversations>, on: Arc<AtomicBool>) {
    thread::spawn(move || {
        let mut shown: Option<i64> = None;
        loop {
            thread::sleep(Duration::from_millis(700));
            if !on.load(Ordering::SeqCst) {
                continue;
            }
            let n = conversations.pending_list().len() as i64;
            let want = (n > 0).then_some(n);
            if want != shown {
                for w in app.webview_windows().values() {
                    let _ = w.set_badge_count(want);
                }
                shown = want;
            }
            if n == 0 {
                on.store(false, Ordering::SeqCst);
            }
        }
    });
}
