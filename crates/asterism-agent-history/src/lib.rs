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
    /// 人とエージェントの発言を並べたもの（検索だけに使う）
    pub text: String,
}

/// エージェントのセッションのファイルを読む口。
pub trait History: Send + Sync {
    /// その作業フォルダで動かしたセッション（順は問わない）
    fn sessions(&self, cwd: &Path) -> Vec<Session>;
}

/// `agentHistory.list` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListArgs {
    /// 作業フォルダ（ワークツリーかリポジトリの絶対パス）
    cwd: String,
    /// 名前と中身で絞る（空白で区切った語がすべて含まれるもの。大文字と小文字は区別しない）
    #[serde(default)]
    query: String,
    /// 返す数の上限（新しい順）
    #[serde(default = "default_limit")]
    limit: usize,
}

fn default_limit() -> usize {
    200
}

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec {
        id: "agentHistory.list".into(),
        title: "その作業フォルダで動かしたエージェントの過去のセッション（新しい順。名前と中身で絞れる）".into(),
        args: schema_for!(ListArgs).to_value(),
        when: None,
        hidden: true,
    }]
}

pub fn run(history: &dyn History, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "agentHistory.list" => {
            let a: ListArgs =
                serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))?;
            if !Path::new(&a.cwd).is_absolute() {
                return Err(CommandError::new(ErrorCode::InvalidArgs, format!("{} は絶対パスで書いてください", a.cwd)));
            }
            Ok(json!(list(history.sessions(Path::new(&a.cwd)), &a.query, a.limit)))
        }
        _ => Err(CommandError::new(
            ErrorCode::NotFound,
            format!("{id} は asterism-agent-history のコマンドではありません"),
        )),
    }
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
    fn relative_cwd_is_rejected() {
        struct None_;
        impl History for None_ {
            fn sessions(&self, _: &Path) -> Vec<Session> {
                vec![]
            }
        }
        assert!(run(&None_, "agentHistory.list", json!({ "cwd": "rel" })).is_err());
        assert_eq!(run(&None_, "agentHistory.list", json!({ "cwd": "/w" })).unwrap(), json!([]));
    }
}
