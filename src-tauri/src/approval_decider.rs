//! エージェントの権限の要求を、設定の承認ルール（asterism-approval）で判定する口を、会話の持ち主に差し込む（組み立てだけ）。
//! 文脈（リポジトリ・タスク・エージェント）は会話を始めたときに渡されたもの。execute なのにコマンドを取り出せないものは、ルールに関係なく人に聞く。

use std::{path::Path, sync::Arc};

use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot, paths::ConfigPaths};
use asterism_approval::{extract::command_of, request::PermissionRequest, rule::RuleAction};
use asterism_session::{agent::PermissionAsk, conversations::Verdict};
use serde_json::Value;

use crate::approval_paths::request_paths;

pub fn decider(paths: ConfigPaths) -> asterism_session::conversations::Decider {
    Arc::new(move |context: &Value, ask: &PermissionAsk| {
        let ctx: ConfigContext = serde_json::from_value(context.clone()).unwrap_or_default();
        let kind = ask.kind.clone().unwrap_or_else(|| "other".into());
        let command = command_of(ask.raw_input.as_ref());
        if kind == "execute" && command.is_none() {
            return Verdict::Ask;
        }
        let base = Path::new(context.get("cwd").and_then(Value::as_str).unwrap_or("/"));
        // リンクの実体と書かれたままの名前の両方で比べる（approval_paths）
        let asked: Vec<&str> = ask.paths.iter().map(String::as_str).collect();
        let request = PermissionRequest {
            agent: ctx.agent.clone().unwrap_or_default(),
            kind,
            command,
            paths: request_paths(&asked, base),
        };
        let decision = asterism_core::approval::decide(&load_snapshot(&paths, &ctx), &request);
        let reason = serde_json::to_string(&decision.reason).unwrap_or_default();
        match decision.action {
            RuleAction::Allow => Verdict::Allow(reason),
            RuleAction::Deny => Verdict::Deny(reason),
            RuleAction::Ask => Verdict::Ask,
        }
    })
}
