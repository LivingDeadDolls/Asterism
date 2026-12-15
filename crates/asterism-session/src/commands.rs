use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::log::SessionLog;

/// 1 回の `session.events` で返す行の上限。
// shortcut: 古い行はこれより先を読み直せない。タイムラインを遡って読むようにするときに、範囲を指定できる引数を足す
const MAX_READ: usize = 5000;

/// `session.append` の 1 行。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Row {
    /// 種類（例: `emit` はエージェントの出力、`user` は利用者の発言、`resolve` は承認への答え）
    kind: String,
    /// 中身（JSON。core は見ない）
    entry: Value,
}

/// `session.append` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AppendArgs {
    /// セッション（タスクの ID、サイドチャットの `side:<ID>`、プロジェクトの `<名前>/@repo`）
    session: String,
    rows: Vec<Row>,
}

/// `session.events` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EventsArgs {
    session: String,
    /// この種類だけ（例: `resolve` で承認の履歴）
    #[serde(default)]
    kind: Option<String>,
    /// 新しいほうから何行か（省略すると上限まで）
    #[serde(default)]
    limit: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

/// この crate のコマンド（画面と CLI が使う。パレットには出さない）。各ウィンドウが自分のセッションを持つので、イベントは出さない。
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<AppendArgs>("session.append", "会話の記録に足す（追記だけ）"),
        spec::<EventsArgs>("session.events", "会話の記録を読む"),
        CommandSpec {
            id: "session.list".into(),
            title: "記録のあるセッションの一覧".into(),
            args: json!({ "type": "object", "additionalProperties": false }),
            when: None,
            hidden: true,
        },
    ]
}

pub fn run(log: &mut dyn SessionLog, id: &str, args: Value) -> Result<Value, CommandError> {
    let failed =
        |e: crate::log::LogError| CommandError::new(ErrorCode::Failed, format!("会話の記録を読み書きできない: {e}"));
    match id {
        "session.append" => {
            let a: AppendArgs = parse(args)?;
            let mut last = 0;
            for r in &a.rows {
                last = log.append(&a.session, &r.kind, &r.entry).map_err(failed)?;
            }
            Ok(json!({ "last": last }))
        }
        "session.events" => {
            let a: EventsArgs = parse(args)?;
            let limit = a.limit.unwrap_or(MAX_READ).min(MAX_READ);
            Ok(json!(log.read(&a.session, a.kind.as_deref(), limit).map_err(failed)?))
        }
        "session.list" => {
            let _: Empty = parse(args)?;
            let list: Vec<Value> = log
                .sessions()
                .map_err(failed)?
                .into_iter()
                .map(|(session, count)| json!({ "session": session, "count": count }))
                .collect();
            Ok(json!(list))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("asterism-session は `{id}` を持っていない"))),
    }
}

fn parse<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    let args = if args.is_null() { json!({}) } else { args };
    serde_json::from_value(args)
        .map_err(|e| CommandError::new(ErrorCode::InvalidArgs, format!("引数が正しくない: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::MemorySessionLog;

    #[test]
    fn every_spec_is_runnable_and_rejects_unknown_args() {
        let mut log = MemorySessionLog::default();
        for s in specs() {
            assert!(s.id.starts_with("session."), "{}", s.id);
            assert_eq!(run(&mut log, &s.id, json!({"bogus": 1})).unwrap_err().code, ErrorCode::InvalidArgs, "{}", s.id);
        }
    }

    #[test]
    fn append_then_read_by_kind() {
        let mut log = MemorySessionLog::default();
        let rows = json!({"session": "web-app/a", "rows": [
            {"kind": "user", "entry": {"text": "直して"}},
            {"kind": "emit", "entry": {"type": "message_chunk", "text": "はい"}},
            {"kind": "resolve", "entry": {"requestId": "r1", "allow": true, "by": "user"}},
        ]});
        assert_eq!(run(&mut log, "session.append", rows).unwrap(), json!({"last": 3}));
        let approvals = run(&mut log, "session.events", json!({"session": "web-app/a", "kind": "resolve"})).unwrap();
        assert_eq!(approvals[0]["entry"]["requestId"], "r1");
        assert_eq!(run(&mut log, "session.list", json!({})).unwrap(), json!([{"session": "web-app/a", "count": 3}]));
    }
}
