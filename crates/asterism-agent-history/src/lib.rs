//! ターミナルで動かしたエージェント（Claude Code・Codex）の過去のセッションの一覧と検索（`agentHistory.list`）。
//! セッションの中身はエージェント自身のファイルにあり、ここでは写さない（読み方は port `History` の adapter が持つ）。

use std::path::Path;

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// 一覧の 1 行。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SessionSummary {
    /// コマンド名（`claude`・`codex`）
    pub agent: String,
    /// セッション ID（再開・分岐に使う）
    pub id: String,
    /// 名前（付けた名前が無ければ最初の発言）
    pub title: String,
    /// 最後に書かれた時刻（UNIX 時刻のミリ秒）
    pub updated: u64,
    /// 発言の数（人とエージェント）
    pub messages: usize,
}

/// 読んだセッション（一覧の行と、検索に使う本文）。
pub struct Session {
    pub summary: SessionSummary,
    /// 人とエージェントの発言を並べたもの（検索と、ワークツリーへの引き継ぎに使う）。発言の頭に `[利用者]`・`[エージェント]` の行
    pub text: String,
}

/// エージェントのセッションのファイルを読む口。
pub trait History: Send + Sync {
    /// その作業フォルダで動かしたセッション（順は問わない）
    fn sessions(&self, cwd: &Path) -> Vec<Session>;
    /// サブエージェントの発言の記録（フックの `agent_transcript_path`）の本文。エージェントの記録の場所の外のファイルは読まず None
    fn subagent_transcript(&self, path: &Path) -> Option<String> {
        let _ = path;
        None
    }
}

/// `agentHistory.list` の引数。その作業フォルダで動かしたエージェントの過去のセッションを、新しい順に返します。名前と中身で絞り込めます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListArgs {
    /// 作業フォルダ（ワークツリーかリポジトリの絶対パス）
    cwd: String,
    /// 名前と中身で絞り込む（空白で区切った語がすべて含まれるもの。大文字と小文字は区別しない）
    #[serde(default)]
    query: String,
    /// 返す数の上限（新しい順）
    #[serde(default = "default_limit")]
    limit: usize,
}

fn default_limit() -> usize {
    200
}

/// `agentHistory.transcript` の引数。セッションの発言（人とエージェント）を返します。長ければ終わりの方を返し、無ければ null です。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct TranscriptArgs {
    /// 作業フォルダ（そのセッションを動かしたフォルダの絶対パス）
    cwd: String,
    /// コマンド名（`claude`・`codex`）
    agent: String,
    /// セッション ID
    id: String,
    /// 返す文字数の上限（多ければ終わりの方を返します）
    #[serde(default = "default_chars")]
    max_chars: usize,
}

/// `agentHistory.subagentTranscript` の引数。サブエージェントの発言の履歴を返します。長ければ終わりの方を返し、読めなければ null です。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SubagentTranscriptArgs {
    /// 履歴のファイルの絶対パス（ターミナルの一覧のサブエージェントの `transcript`）
    path: String,
    /// 返す文字数の上限（多ければ終わりの方を返します）
    #[serde(default = "default_chars")]
    max_chars: usize,
}

fn default_chars() -> usize {
    40_000
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "agentHistory.list".into(),
            title: "過去のセッションの一覧".into(),
            args: schema_for!(ListArgs).to_value(),
            when: None,
            hidden: true,
        },
        CommandSpec {
            id: "agentHistory.transcript".into(),
            title: "セッションの履歴を読む".into(),
            args: schema_for!(TranscriptArgs).to_value(),
            when: None,
            hidden: true,
        },
        CommandSpec {
            id: "agentHistory.subagentTranscript".into(),
            title: "サブエージェントの履歴を読む".into(),
            args: schema_for!(SubagentTranscriptArgs).to_value(),
            when: None,
            hidden: true,
        },
    ]
}

pub fn run(history: &dyn History, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "agentHistory.list" => {
            let a: ListArgs =
                serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))?;
            if !Path::new(&a.cwd).is_absolute() {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("{} には絶対パスを指定してください", a.cwd),
                ));
            }
            Ok(json!(list(history.sessions(Path::new(&a.cwd)), &a.query, a.limit)))
        }
        "agentHistory.transcript" => {
            let a: TranscriptArgs =
                serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))?;
            if !Path::new(&a.cwd).is_absolute() {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("{} には絶対パスを指定してください", a.cwd),
                ));
            }
            let found = history
                .sessions(Path::new(&a.cwd))
                .into_iter()
                .find(|s| s.summary.agent == a.agent && s.summary.id == a.id);
            Ok(json!(found.map(|s| tail(&s.text, a.max_chars))))
        }
        "agentHistory.subagentTranscript" => {
            let a: SubagentTranscriptArgs =
                serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))?;
            if !Path::new(&a.path).is_absolute() {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("{} には絶対パスを指定してください", a.path),
                ));
            }
            Ok(json!(history.subagent_transcript(Path::new(&a.path)).map(|t| tail(&t, a.max_chars))))
        }
        _ => Err(CommandError::new(
            ErrorCode::NotFound,
            format!("{id} は asterism-agent-history のコマンドではありません"),
        )),
    }
}

/// 終わりの max 文字（文字の途中で切らない）
pub fn tail(text: &str, max: usize) -> String {
    let n = text.chars().count();
    text.chars().skip(n.saturating_sub(max)).collect()
}

/// 語がすべて（名前か本文に）含まれるものを、新しい順に limit 件。
pub fn list(sessions: Vec<Session>, query: &str, limit: usize) -> Vec<SessionSummary> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut hits: Vec<SessionSummary> = sessions
        .into_iter()
        .filter(|s| {
            let (title, text) = (s.summary.title.to_lowercase(), s.text.to_lowercase());
            words.iter().all(|w| title.contains(w) || text.contains(w))
        })
        .map(|s| s.summary)
        .collect();
    hits.sort_by_key(|s| std::cmp::Reverse(s.updated));
    hits.truncate(limit);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(id: &str, title: &str, updated: u64, text: &str) -> Session {
        Session {
            summary: SessionSummary {
                agent: "claude".into(),
                id: id.into(),
                title: title.into(),
                updated,
                messages: 1,
            },
            text: text.into(),
        }
    }

    #[test]
    fn filters_by_all_words_in_title_or_text_newest_first() {
        let all = || {
            vec![
                s("a", "ログインを直す", 1, "redirect の不具合"),
                s("b", "CSV 出力", 3, "export"),
                s("c", "Login fix", 2, ""),
            ]
        };
        let ids = |q: &str, n| list(all(), q, n).into_iter().map(|x| x.id).collect::<Vec<_>>();
        assert_eq!(ids("", 10), ["b", "c", "a"]);
        assert_eq!(ids("login", 10), ["c"]);
        assert_eq!(ids("ログイン Redirect", 10), ["a"]);
        assert_eq!(ids("", 1), ["b"]);
    }

    #[test]
    fn transcript_is_the_end_of_the_matching_session() {
        struct Two;
        impl History for Two {
            fn sessions(&self, _: &Path) -> Vec<Session> {
                vec![s("a", "t", 1, "あいうえお"), s("b", "t", 2, "x")]
            }
        }
        let r = |id: &str| {
            run(&Two, "agentHistory.transcript", json!({ "cwd": "/w", "agent": "claude", "id": id, "maxChars": 3 }))
                .unwrap()
        };
        assert_eq!(r("a"), json!("うえお"));
        assert_eq!(r("none"), Value::Null);
    }

    #[test]
    fn relative_cwd_is_rejected() {
        struct None_;
        impl History for None_ {
            fn sessions(&self, _: &Path) -> Vec<Session> {
                vec![]
            }
        }
        assert!(run(&None_, "agentHistory.list", json!({ "cwd": "rel" })).is_err());
        assert!(run(&None_, "agentHistory.subagentTranscript", json!({ "path": "rel.jsonl" })).is_err());
        assert_eq!(run(&None_, "agentHistory.subagentTranscript", json!({ "path": "/a.jsonl" })).unwrap(), Value::Null);
        assert_eq!(run(&None_, "agentHistory.list", json!({ "cwd": "/w" })).unwrap(), json!([]));
    }
}
