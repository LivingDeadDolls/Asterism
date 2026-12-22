//! ターミナルで動くエージェントの TUI のフック（CLI の `asterism hook claude|codex <イベント>`）を受けるコマンド `agent.hook` を、
//! core に登録する（組み立てだけ。判定は asterism-core の `approval::decide`、ツールの読み取りは asterism-approval の `claude`）。
//! - PermissionRequest: 承認ルールで allow / deny が決まれば、その答え（Claude Code のフックの出力）を返す。決まらなければ何も返さず
//!   （Claude Code が人に聞く）、ターミナルの状態を承認待ちにする。
//! - PreToolUse: 承認ルールが deny のときだけ止める（確認の出ない操作にも deny を効かせる）。
//! - UserPromptSubmit / Stop / SessionEnd: ターミナルの状態を、作業中 / 入力待ち / いない にする。
//! - SubagentStart / SubagentStop と Agent ツールの PreToolUse / PostToolUse: サブエージェントの一覧（asterism-terminal の `subagents`）。
//! - Notification の idle_prompt（入力待ちが続いた）: 入力待ちにする（TUI の確認で人が断ったときは、ほかのフックが来ないため）。
//! - Codex（SessionStart だけ）: セッション ID を覚えるだけ。

use std::{path::Path, sync::Arc};

use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot, paths::ConfigPaths};
use asterism_approval::{claude::claude_request, request::PermissionRequest, rule::RuleAction};

use crate::approval_paths::request_paths;
use asterism_core::core::Core;
use asterism_kernel::command::CommandSpec;
use asterism_terminal::{agent::Report, saved::AgentSession};
use serde_json::{Value, json};

pub fn register(core: &Arc<Core>, paths: ConfigPaths) {
    let spec = CommandSpec {
        id: "agent.hook".into(),
        title: "エージェントのフックを受け取る".into(),
        args: json!({ "type": "object" }),
        when: None,
        hidden: true,
    };
    let terminals = core.terminals();
    let handler = Arc::new(move |args: Value| {
        let event = args["event"].as_str().unwrap_or_default();
        let terminal = args["terminal"].as_str();
        let report = |r: Report, message: Option<String>| {
            if let Some(id) = terminal {
                let _ = terminals.report(id, &r, message);
            }
        };
        // どのフックにもセッション ID が載っている。覚えておき、再開・休止・アプリを閉じたときの「再開」・ワークツリーへの引き継ぎに使う
        if let (Some(id), Some(session)) = (terminal, agent_session(&args)) {
            let _ = terminals.set_agent_session(id, session);
        }
        // Codex は SessionStart だけを渡している（承認と状態の分岐は Claude Code の入力の形。Codex の状態は端末の通知で分かる）
        // shortcut: 終わったことは前面がシェルに戻ったこと（poll_status、1 秒ごと）で知り、覚えた ID を消す。1 秒の間に起動し直すと、
        // 最初のターンまで前の ID が残る。困ったら SessionEnd も渡して Report::End にする
        if args["tui"] == "codex" {
            return Ok(json!({ "stdout": "" }));
        }
        // サブエージェントの一覧（SubagentStart・SubagentStop・Agent ツールの呼び出し・SessionEnd を読む）
        if let Some(id) = terminal {
            let _ = terminals.subagent_hook(id, event, &args["input"]);
        }
        let ctx = || {
            let mut ctx: ConfigContext = serde_json::from_value(args["context"].clone()).unwrap_or_default();
            // フックを送ってきたエージェント（タスクのエージェントと違うことがある）の上書きとルールで判定する
            ctx.agent = Some(args["agent"].as_str().filter(|a| !a.is_empty()).unwrap_or("claude").to_string());
            ctx
        };
        let stdout = match event {
            "PermissionRequest" => {
                let answer = permission(&paths, &ctx(), &args["input"]);
                if answer.is_none() {
                    report(Report::Permission, Some(ask_title(&args["input"])));
                }
                answer.unwrap_or_default()
            }
            "PreToolUse" => pre_tool_use(&paths, &ctx(), &args["input"]).unwrap_or_default(),
            "UserPromptSubmit" => {
                report(Report::Prompt, None);
                String::new()
            }
            "Stop" => {
                report(Report::Stop, None);
                String::new()
            }
            "Notification" if args["input"]["notification_type"] == "idle_prompt" => {
                report(Report::Stop, None);
                String::new()
            }
            "SessionEnd" => {
                report(Report::End, None);
                String::new()
            }
            _ => String::new(),
        };
        Ok(json!({ "stdout": stdout }))
    });
    if let Err(e) = core.register(spec, handler) {
        eprintln!("asterism: agent.hook を登録できません: {e:?}");
    }
}

/// フックが知らせたセッション（エージェントはコマンド名。前の版の CLI は tui を送らず、Claude Code だけが呼んでいた）
fn agent_session(args: &Value) -> Option<AgentSession> {
    let agent = if args["tui"] == "codex" { "codex" } else { "claude" };
    let id = args["input"]["session_id"].as_str().filter(|s| !s.is_empty())?;
    Some(AgentSession { agent: agent.into(), id: Some(id.into()) })
}

/// 承認ルールで決まれば、Claude Code の PermissionRequest のフックの出力（JSON の文字列）。決まらなければ None。
fn permission(paths: &ConfigPaths, ctx: &ConfigContext, input: &Value) -> Option<String> {
    let (_, action, message) = decide(paths, ctx, input, false)?;
    let behavior = match action {
        RuleAction::Allow => json!({ "behavior": "allow" }),
        RuleAction::Deny => json!({ "behavior": "deny", "message": message }),
        RuleAction::Ask => return None,
    };
    Some(json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": behavior } }).to_string())
}

/// ツールを使う前（確認が出ない操作も含む）: deny のときだけ止める。allow・ask は何も返さず、Claude Code の権限の設定と
/// PermissionRequest に任せる（ここで allow を返すと、利用者の Claude Code の deny を飛ばすため）。
/// TUI を全許可（bypassPermissions）や acceptEdits で動かしても、Asterism の deny（locked を含む）を効かせる。
/// MCP のツール（mcp__ で始まる）は種類 other として判定する（全許可では誰も聞かないので、other の deny をここで効かせる）。
/// plan モードの計画ファイル（Claude Code が ~/.claude/plans/… に Write で書く）の編集だけは止めない（調査の「edit は deny」で計画を書けなくなるため）
fn pre_tool_use(paths: &ConfigPaths, ctx: &ConfigContext, input: &Value) -> Option<String> {
    let (kind, action, message) = decide(paths, ctx, input, true)?;
    let planning = input["permission_mode"] == "plan" && kind == "edit" && plan_file(&input["tool_input"]);
    (action == RuleAction::Deny && !planning).then(|| {
        json!({ "hookSpecificOutput": { "hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": message } })
            .to_string()
    })
}

/// Claude Code の計画ファイル（<設定のフォルダ>/plans/<名前>.md。設定のフォルダは既定で ~/.claude）への書き込みか
fn plan_file(tool_input: &Value) -> bool {
    let path = Path::new(tool_input["file_path"].as_str().unwrap_or_default());
    let dir = path.parent().filter(|d| d.file_name().is_some_and(|n| n == "plans"));
    // shortcut: CLAUDE_CONFIG_DIR で設定のフォルダを変えた人・plansDirectory で計画の場所を変えた人の計画ファイルは見分けない。
    // 困る人が出たら、フックの環境変数と Claude Code の設定から計画の場所を読む
    path.is_absolute()
        && path.extension().is_some_and(|e| e == "md")
        && !path.components().any(|c| c == std::path::Component::ParentDir)
        && dir.and_then(Path::parent).and_then(Path::file_name).is_some_and(|n| n == ".claude")
}

/// フックの入力（tool_name・tool_input・cwd）を承認ルールで判定する。読めないツールは None（unknown_as_other なら MCP のツールを種類 other として判定）。
/// 要求の種類と拒否の文も返す
fn decide(
    paths: &ConfigPaths,
    ctx: &ConfigContext,
    input: &Value,
    unknown_as_other: bool,
) -> Option<(String, RuleAction, String)> {
    let cwd = Path::new(input["cwd"].as_str()?);
    let agent = ctx.agent.clone().unwrap_or_else(|| "claude".into());
    // リンクの実体と書かれたままの名前の両方で比べる（approval_paths）
    let req = claude_request(&agent, input["tool_name"].as_str()?, &input["tool_input"], |p| request_paths(&[p], cwd))
        .or_else(|| {
            // MCP のツール（mcp__<サーバー>__<ツール>）だけ。一覧に無い組み込みのツール（TodoWrite・ExitPlanMode・Agent など）は答えない
            let mcp = input["tool_name"].as_str().is_some_and(|t| t.starts_with("mcp__"));
            (unknown_as_other && mcp).then(|| PermissionRequest {
                agent: agent.clone(),
                kind: "other".into(),
                command: None,
                paths: vec![],
            })
        })?;
    let decision = asterism_core::approval::decide(&load_snapshot(paths, ctx), &req);
    let reason = serde_json::to_string(&decision.reason).unwrap_or_default();
    Some((req.kind, decision.action, format!("Asterism の承認ルールで拒否されました（{reason}）")))
}

/// 承認待ちの見出し（通知とカードに出す）: `Bash: npm test`・`Edit src/a.ts` など。
fn ask_title(input: &Value) -> String {
    let tool = input["tool_name"].as_str().unwrap_or("ツール");
    let t = &input["tool_input"];
    let what = t["command"].as_str().or_else(|| t["file_path"].as_str()).or_else(|| t["url"].as_str()).unwrap_or("");
    // 文字列の前方一致だと、隣のフォルダ（/w/app と /w/app-old）まで相対に見える
    let what = input["cwd"]
        .as_str()
        .and_then(|cwd| Path::new(what).strip_prefix(cwd).ok())
        .and_then(Path::to_str)
        .unwrap_or(what);
    if what.is_empty() { tool.to_string() } else { format!("{tool} {what}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_session_is_recorded_under_the_tui_not_the_profile() {
        let session =
            |tui: Value| agent_session(&json!({ "agent": "codex-fast", "tui": tui, "input": { "session_id": "s1" } }));
        assert_eq!(session(json!("codex")), Some(AgentSession { agent: "codex".into(), id: Some("s1".into()) }));
        assert_eq!(session(Value::Null).unwrap().agent, "claude", "前の版の CLI（tui を送らない）は Claude Code");
        assert_eq!(agent_session(&json!({ "tui": "codex", "input": {} })), None);
    }

    #[test]
    fn ask_titles_are_short_and_relative() {
        let edit = json!({ "cwd": "/w/t", "tool_name": "Edit", "tool_input": { "file_path": "/w/t/src/a.ts" } });
        assert_eq!(ask_title(&edit), "Edit src/a.ts");
        let next_door =
            json!({ "cwd": "/w/app", "tool_name": "Edit", "tool_input": { "file_path": "/w/app-old/config" } });
        assert_eq!(ask_title(&next_door), "Edit /w/app-old/config", "名前の先頭が同じ隣のフォルダは相対にしない");
        assert_eq!(
            ask_title(&json!({ "tool_name": "Bash", "tool_input": { "command": "npm test" } })),
            "Bash npm test"
        );
        assert_eq!(ask_title(&json!({ "tool_name": "mcp__x" })), "mcp__x");
    }

    #[test]
    fn pre_tool_use_answers_only_deny() {
        let home = tempfile::tempdir().unwrap();
        let rules = "[approval]\nmode = 'full_access'\n[[approval.rules]]\nkind = 'edit'\npaths = ['**/.env']\naction = 'deny'\n";
        std::fs::write(home.path().join("config.toml"), rules).unwrap();
        let paths = ConfigPaths::new(home.path());
        let ctx = ConfigContext { agent: Some("claude".into()), ..Default::default() };
        let cwd = home.path().join("w");
        let edit = |file: &str| json!({ "cwd": cwd, "tool_name": "Edit", "tool_input": { "file_path": cwd.join(file), "old_string": "a", "new_string": "b" } });
        let out: Value = serde_json::from_str(&pre_tool_use(&paths, &ctx, &edit(".env")).unwrap()).unwrap();
        assert_eq!(out["hookSpecificOutput"]["permissionDecision"], "deny");
        // plan モードでは計画ファイルの編集だけを止めない
        let mut planning = edit(".env");
        planning["permission_mode"] = json!("plan");
        assert!(pre_tool_use(&paths, &ctx, &planning).is_some(), "plan モードでも計画ファイルの外は止める");
        planning["tool_input"]["file_path"] = json!(home.path().join(".claude/plans/a-plan.md"));
        assert_eq!(pre_tool_use(&paths, &ctx, &planning), None);
        // MCP のツールは種類 other の deny に一致する
        let rules = "[approval]\nmode = 'full_access'\n[[approval.rules]]\nkind = 'other'\naction = 'deny'\n";
        std::fs::write(home.path().join("config.toml"), rules).unwrap();
        let mcp = json!({ "cwd": cwd, "tool_name": "mcp__x__write", "tool_input": {} });
        assert!(pre_tool_use(&paths, &ctx, &mcp).is_some());
        assert_eq!(permission(&paths, &ctx, &mcp), None);
        // 一覧に無い組み込みのツールは止めない（計画の提示・ToDo・サブエージェントが使えなくなるため）
        let exit_plan = json!({ "cwd": cwd, "tool_name": "ExitPlanMode", "tool_input": {} });
        assert_eq!(pre_tool_use(&paths, &ctx, &exit_plan), None);
        // allow は答えない（Claude Code の権限の設定に任せる）。PermissionRequest では allow を返す
        assert_eq!(pre_tool_use(&paths, &ctx, &edit("src/a.ts")), None);
        assert!(permission(&paths, &ctx, &edit("src/a.ts")).unwrap().contains("\"allow\""));
    }
}
