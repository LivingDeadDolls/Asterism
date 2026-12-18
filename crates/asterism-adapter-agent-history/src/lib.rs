//! エージェントのセッションのファイルを読む adapter（asterism-agent-history の port `History`）。
//! - Claude Code: `<claude>/projects/<作業フォルダの記号を - にしたもの>/<セッション ID>.jsonl`
//! - Codex: `<codex>/sessions/**/rollout-*.jsonl`（最初の行 `session_meta` に ID と作業フォルダ）
//!
//! どちらもエージェントの中の形式なので、知らない行・読めない行は飛ばす。ファイルには書かない（消さない）。

use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use asterism_agent_history::{History, Session, SessionSummary};
use serde_json::Value;

/// 検索と引き継ぎに使う本文の上限（1 セッションあたり）。
/// shortcut: 長いセッションは初めの方だけを持つ（引き継ぎには終わりの方が欲しい）。引き継ぎで足りなければ、終わりから読む口を足す
const TEXT_MAX: usize = 256 * 1024;
/// 一覧の名前の長さの上限（文字）
const TITLE_MAX: usize = 120;

pub struct AgentFiles {
    /// `~/.claude`
    pub claude: PathBuf,
    /// `~/.codex`
    pub codex: PathBuf,
}

impl AgentFiles {
    /// 利用者のホームの下（`~/.claude`・`~/.codex`）
    pub fn from_home(home: &Path) -> Self {
        Self { claude: home.join(".claude"), codex: home.join(".codex") }
    }
}

impl History for AgentFiles {
    fn sessions(&self, cwd: &Path) -> Vec<Session> {
        let mut out = claude_sessions(&self.claude.join("projects").join(claude_dir_name(cwd)), cwd);
        out.extend(codex_sessions(&self.codex.join("sessions"), cwd));
        out
    }

    fn subagent_transcript(&self, path: &Path) -> Option<String> {
        // 画面から来たパスなので、Claude Code のサブエージェントの記録（projects/…/subagents/[workflows/<ID>/]agent-*.jsonl）の形のものだけを読む
        let name = path.file_name()?.to_str()?;
        let inside = path.starts_with(self.claude.join("projects"))
            && !path.components().any(|c| c == std::path::Component::ParentDir)
            && path.parent()?.ancestors().any(|d| d.file_name().is_some_and(|n| n == "subagents"))
            && name.starts_with("agent-")
            && name.ends_with(".jsonl");
        if !inside {
            return None;
        }
        let mut c = Collect::new();
        for line in raw_lines(path).filter(|l| claude_wanted(l)).filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        {
            // サブエージェントの記録は、どの行も isSidechain が true
            match line["type"].as_str() {
                Some(kind @ ("user" | "assistant")) if line["isMeta"] != true => {
                    c.message(kind == "user", texts(&line["message"]["content"]))
                }
                _ => {}
            }
        }
        (c.messages > 0).then_some(c.text)
    }
}

/// Claude Code が作業フォルダから付けるフォルダ名（英数字以外を `-` にする）
fn claude_dir_name(cwd: &Path) -> String {
    cwd.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

fn updated(path: &Path) -> u64 {
    path.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn lines(path: &Path) -> impl Iterator<Item = Value> {
    raw_lines(path).filter_map(|l| serde_json::from_str(&l).ok())
}

/// UTF-8 でない行も、その後ろの行も読む（道具の出力に壊れた文字が混ざることがある）
fn raw_lines(path: &Path) -> impl Iterator<Item = String> {
    File::open(path).ok().into_iter().flat_map(|f| {
        BufReader::new(f).split(b'\n').map_while(Result::ok).map(|l| String::from_utf8_lossy(&l).into_owned())
    })
}

/// Claude Code の行のうち、読む要るもの（発言と名前）。ファイルは大きくなる（道具の出力・送った中身の記録）ので、
/// JSON として読む前に文字で絞る
fn claude_wanted(raw: &str) -> bool {
    [r#""type":"user""#, r#""type":"assistant""#, r#""custom-title""#].iter().any(|k| raw.contains(k))
}

/// 人が書いた発言か（`<command-name>` などの道具の出力や、前置きの指示は除く。
/// Codex は AGENTS.md の中身を `# AGENTS.md instructions for <パス>` で始まる利用者の発言として記録する）
fn human(text: &str) -> bool {
    let t = text.trim_start();
    !t.is_empty() && !t.starts_with('<') && !t.starts_with("# AGENTS.md instructions for ")
}

/// 発言の中の文字（文字列か、`text`・`input_text`・`output_text` の塊の並び）
fn texts(content: &Value) -> Vec<String> {
    match content {
        Value::String(s) => vec![s.clone()],
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| matches!(b["type"].as_str(), Some("text" | "input_text" | "output_text")))
            .filter_map(|b| b["text"].as_str().map(str::to_string))
            .collect(),
        _ => vec![],
    }
}

/// 集めたものから 1 行を作る
struct Collect {
    title: Option<String>,
    first: Option<String>,
    messages: usize,
    text: String,
}

impl Collect {
    fn new() -> Self {
        Self { title: None, first: None, messages: 0, text: String::new() }
    }

    fn message(&mut self, user: bool, parts: Vec<String>) {
        let parts: Vec<String> = parts.into_iter().filter(|p| !user || human(p)).collect();
        if parts.is_empty() {
            return;
        }
        self.messages += 1;
        if user && self.first.is_none() {
            self.first = Some(parts[0].clone());
        }
        if self.text.len() < TEXT_MAX {
            self.text.push_str(if user { "[利用者]\n" } else { "[エージェント]\n" });
        }
        for p in parts {
            if self.text.len() < TEXT_MAX {
                self.text.push_str(&p);
                self.text.push('\n');
            }
        }
    }

    fn into_session(self, agent: &str, id: String, updated: u64) -> Option<Session> {
        // 発言の無いセッション（起動しただけ）は続きから始められないので出さない
        if self.messages == 0 {
            return None;
        }
        let title = self.title.or(self.first).unwrap_or_default();
        let title: String = title.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(TITLE_MAX).collect();
        Some(Session {
            summary: SessionSummary { agent: agent.into(), id, title, updated, messages: self.messages },
            text: self.text,
        })
    }
}

/// `cwd` のセッション。フォルダ名は英数字以外を `-` にしたものなので、`/w/web-app` と `/w/web/app` が同じフォルダになる。
/// 発言に残る作業フォルダ（`cwd`）が違うセッションは除く（cwd の無い古い形式は残す）
fn claude_sessions(dir: &Path, cwd: &Path) -> Vec<Session> {
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .filter_map(|path| {
            let id = path.file_stem()?.to_string_lossy().into_owned();
            let mut c = Collect::new();
            let mut first_cwd: Option<String> = None;
            for line in
                raw_lines(&path).filter(|l| claude_wanted(l)).filter_map(|l| serde_json::from_str::<Value>(&l).ok())
            {
                if first_cwd.is_none() {
                    first_cwd = line["cwd"].as_str().map(str::to_string);
                }
                match line["type"].as_str() {
                    Some("custom-title") => c.title = line["customTitle"].as_str().map(str::to_string),
                    Some(kind @ ("user" | "assistant")) if line["isMeta"] != true && line["isSidechain"] != true => {
                        c.message(kind == "user", texts(&line["message"]["content"]));
                    }
                    _ => {}
                }
            }
            if first_cwd.is_some_and(|c| Path::new(&c) != cwd) {
                return None;
            }
            c.into_session("claude", id, updated(&path))
        })
        .collect()
}

fn codex_sessions(dir: &Path, cwd: &Path) -> Vec<Session> {
    let mut files = vec![];
    walk(dir, &mut files);
    files
        .into_iter()
        .filter_map(|path| {
            let mut it = lines(&path);
            let meta = it.next()?;
            if meta["type"] != "session_meta" || Path::new(meta["payload"]["cwd"].as_str()?) != cwd {
                return None;
            }
            let id = meta["payload"]["id"].as_str()?.to_string();
            let mut c = Collect::new();
            for line in it {
                let p = &line["payload"];
                if line["type"] == "response_item" && p["type"] == "message" {
                    match p["role"].as_str() {
                        Some("user") => c.message(true, texts(&p["content"])),
                        Some("assistant") => c.message(false, texts(&p["content"])),
                        _ => {}
                    }
                }
            }
            c.into_session("codex", id, updated(&path))
        })
        .collect()
}

/// `rollout-*.jsonl` を下のフォルダまで集める
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for path in entries.filter_map(Result::ok).map(|e| e.path()) {
        if path.is_dir() {
            walk(&path, out);
        } else if path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("rollout-"))
            && path.extension().is_some_and(|e| e == "jsonl")
        {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, lines: &[Value]) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let body: Vec<String> = lines.iter().map(Value::to_string).collect();
        std::fs::write(path, body.join("\n") + "\n").unwrap();
    }

    #[test]
    fn reads_subagent_transcripts_only_where_claude_keeps_them() {
        let home = tempfile::tempdir().unwrap();
        let files = AgentFiles::from_home(home.path());
        let lines = [
            serde_json::json!({ "type": "user", "isSidechain": true, "message": { "content": "ファイルを数えて" } }),
            serde_json::json!({ "type": "assistant", "isSidechain": true, "message": { "content": [{ "type": "tool_use" }] } }),
            serde_json::json!({ "type": "user", "isSidechain": true, "message": { "content": [{ "type": "tool_result" }] } }),
            serde_json::json!({ "type": "assistant", "isSidechain": true, "message": { "content": [{ "type": "text", "text": "2 件です" }] } }),
        ];
        let path = files.claude.join("projects/-w-web-app/s-1/subagents/agent-a1.jsonl");
        write(&path, &lines);
        let text = files.subagent_transcript(&path).unwrap();
        assert!(text.contains("ファイルを数えて") && text.contains("2 件です"));
        // Workflow のサブエージェントは一段深い（subagents/workflows/<ID>/agent-*.jsonl）
        let workflow = files.claude.join("projects/-w-web-app/s-1/subagents/workflows/w1/agent-a2.jsonl");
        write(&workflow, &lines);
        assert!(files.subagent_transcript(&workflow).is_some());
        // 記録の場所の外・形の違うファイルは読まない
        let outside = home.path().join("subagents/agent-a1.jsonl");
        write(&outside, &lines);
        assert_eq!(files.subagent_transcript(&outside), None);
        let session = files.claude.join("projects/-w-web-app/s-1.jsonl");
        write(&session, &lines);
        assert_eq!(files.subagent_transcript(&session), None);
        let up = files.claude.join("projects/-w-web-app/s-1/subagents/../../../../subagents/agent-a1.jsonl");
        assert_eq!(files.subagent_transcript(&up), None);
    }

    #[test]
    fn a_line_that_is_not_utf8_does_not_hide_the_lines_after_it() {
        let home = tempfile::tempdir().unwrap();
        let files = AgentFiles::from_home(home.path());
        let path = files.claude.join("projects/-w-app/s-1.jsonl");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut body = b"{\"type\":\"user\",\"message\":{\"content\":\"\xff\"}}\n".to_vec();
        body.extend_from_slice(r#"{"type":"user","message":{"content":"後ろの発言"}}"#.as_bytes());
        std::fs::write(&path, body).unwrap();
        let s = files.sessions(Path::new("/w/app"));
        assert_eq!(s.len(), 1);
        assert!(s[0].text.contains("後ろの発言"));
    }

    #[test]
    fn reads_claude_and_codex_sessions_of_the_folder_only() {
        let home = tempfile::tempdir().unwrap();
        let files = AgentFiles::from_home(home.path());
        let cwd = Path::new("/w/web.app/fix");
        let claude_dir = files.claude.join("projects/-w-web-app-fix");
        write(
            &claude_dir.join("s-1.jsonl"),
            &[
                serde_json::json!({ "type": "user", "isMeta": true, "message": { "content": "<command>" } }),
                serde_json::json!({ "type": "user", "message": { "content": "ログインを直して" } }),
                serde_json::json!({ "type": "assistant", "message": { "content": [{ "type": "text", "text": "直しました" }, { "type": "tool_use" }] } }),
                serde_json::json!({ "type": "user", "message": { "content": [{ "type": "tool_result" }] } }),
                serde_json::json!({ "type": "custom-title", "customTitle": "login fix" }),
                serde_json::json!("not an object"),
            ],
        );
        write(&claude_dir.join("empty.jsonl"), &[serde_json::json!({ "type": "session-owner" })]);
        // 同じフォルダ名になる別の作業フォルダ（/w/web/app/fix）のセッションは入れない
        write(
            &claude_dir.join("other.jsonl"),
            &[
                serde_json::json!({ "type": "user", "cwd": "/w/web/app/fix", "message": { "content": "別のプロジェクト" } }),
            ],
        );
        let rollout = |id: &str, dir: &str| {
            vec![
                serde_json::json!({ "type": "session_meta", "payload": { "id": id, "cwd": dir } }),
                serde_json::json!({ "type": "response_item", "payload": { "type": "message", "role": "user", "content": [{ "type": "input_text", "text": "<environment_context>" }] } }),
                serde_json::json!({ "type": "response_item", "payload": { "type": "message", "role": "user", "content": [{ "type": "input_text", "text": "# AGENTS.md instructions for /w/web\n\n<INSTRUCTIONS>x</INSTRUCTIONS>" }] } }),
                serde_json::json!({ "type": "response_item", "payload": { "type": "message", "role": "user", "content": [{ "type": "input_text", "text": "CSV を出して" }] } }),
            ]
        };
        write(&files.codex.join("sessions/2026/12/16/rollout-a.jsonl"), &rollout("u-1", "/w/web.app/fix"));
        write(&files.codex.join("sessions/2026/12/16/rollout-b.jsonl"), &rollout("u-2", "/elsewhere"));

        let mut got: Vec<(String, String, String, usize)> = files
            .sessions(cwd)
            .into_iter()
            .map(|s| (s.summary.agent, s.summary.id, s.summary.title, s.summary.messages))
            .collect();
        got.sort();
        assert_eq!(
            got,
            [
                ("claude".into(), "s-1".into(), "login fix".into(), 2),
                ("codex".into(), "u-1".into(), "CSV を出して".into(), 1),
            ]
        );
        let text = files.sessions(cwd).into_iter().find(|s| s.summary.id == "s-1").unwrap().text;
        assert!(text.contains("直しました"), "検索にはエージェントの発言も使う");
    }
}
