//! 会話で起きたこと（権限の要求・ターンの終わり・誤り）で、設定のフック（`hooks.on`）を動かす口を、会話の持ち主に差し込む（組み立てだけ）。
//! 設定は会話を始めたときの文脈（リポジトリ・タスク・エージェント）で読む。フックは作業フォルダ（ワークツリー）で、別のスレッドで動かす。

use std::{path::PathBuf, sync::Arc, thread};

use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot, paths::ConfigPaths};
use asterism_adapter_hooks::run_hook;
use asterism_adapter_macos::keychain::{self, Keychain, SecretSource};
use asterism_approval::matcher::text_matches;
use asterism_config::model::notifications::AgentEvent;
use asterism_session::conversations::{Happening, Observer};
use serde_json::{Value, json};

pub fn observer(paths: ConfigPaths) -> Observer {
    Arc::new(move |what: Happening, session: &str, context: &Value, detail: &Value| {
        let ctx: ConfigContext = serde_json::from_value(context.clone()).unwrap_or_default();
        let event = match what {
            Happening::ApprovalRequested => AgentEvent::ApprovalRequested,
            Happening::TurnFinished => AgentEvent::TurnFinished,
            Happening::Error => AgentEvent::Error,
        };
        let agent = ctx.agent.clone().unwrap_or_default();
        let repo = ctx.repo_name.clone().unwrap_or_default();
        let hooks: Vec<_> = load_snapshot(&paths, &ctx)
            .config
            .hooks
            .matching(event, &agent, &repo, &text_matches)
            .into_iter()
            .cloned()
            .collect();
        if hooks.is_empty() {
            return;
        }
        let cwd = PathBuf::from(context.get("cwd").and_then(Value::as_str).unwrap_or("/"));
        let payload = json!({
            "event": what,
            "session": session,
            "agent": agent,
            "repo": repo,
            "task": ctx.task,
            "cwd": cwd,
            "detail": detail,
        })
        .to_string();
        thread::spawn(move || {
            for mut hook in hooks {
                // webhook の URL が keychain:<名前> なら、送る直前に読む（読めなければ webhook だけ飛ばし、名前と理由を出す）
                if let Some(name) = hook.webhook.as_deref().and_then(|u| u.strip_prefix(keychain::PREFIX)) {
                    let read = Keychain.read(name);
                    if let Err(why) = &read {
                        eprintln!("asterism: webhook の URL をキーチェーンの {name} から読めません: {why}");
                    }
                    hook.webhook = read.ok();
                }
                let r = run_hook(&hook, &payload, &cwd);
                for e in [r.run, r.webhook].into_iter().flatten().filter_map(Result::err) {
                    eprintln!("asterism: フックが失敗しました: {e}");
                }
            }
        });
    })
}
