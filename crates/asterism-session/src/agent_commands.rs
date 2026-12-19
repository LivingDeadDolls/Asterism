use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    agent::{AgentSpec, McpServerSpec},
    conversations::Conversations,
};

/// `agent.start` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StartArgs {
    /// 会話のキー（タスクの ID など）
    session: String,
    /// エージェントを起動するプログラム（設定 `agents.profiles.<名前>.command`）
    program: String,
    #[serde(default)]
    args: Vec<String>,
    /// 作業フォルダ（絶対パス）
    cwd: String,
    /// 承認ルールの判定に渡す文脈（`repoRoot`・`repoName`・`task`・`agent`）
    #[serde(default)]
    context: Value,
    /// エージェントに渡す環境変数（設定 `agents.profiles.<名前>.env`）。`keychain:` で始まる値は読まずに飛ばす
    #[serde(default)]
    env: std::collections::BTreeMap<String, String>,
    /// セッションを作るときにエージェントへ渡す MCP サーバー（設定 `mcp.servers` のうち、このエージェントに渡すもの）
    #[serde(default, rename = "mcpServers")]
    mcp_servers: Vec<McpServerSpec>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SendArgs {
    session: String,
    text: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SessionArgs {
    session: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnswerArgs {
    /// `agent.pending` の id
    id: u64,
    allow: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

fn no_args(id: &str, title: &str) -> CommandSpec {
    CommandSpec {
        id: id.into(),
        title: title.into(),
        args: json!({ "type": "object", "additionalProperties": false }),
        when: None,
        hidden: true,
    }
}

/// エージェントの会話のコマンド（画面と CLI が使う。パレットには出さない）。
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<StartArgs>("agent.start", "エージェントとの会話を始める（前の会話があれば session/load で戻す）"),
        spec::<SendArgs>("agent.send", "エージェントに発言を送る（ターンの終わりは待たない）"),
        spec::<SessionArgs>("agent.cancel", "エージェントのターンを取り消す"),
        spec::<SessionArgs>("agent.stop", "エージェントを止める"),
        no_args("agent.pending", "答えを待っている権限の一覧"),
        spec::<AnswerArgs>("agent.answer", "権限に答える"),
        no_args("agent.status", "会話の一覧（エージェントのセッション・ターンの途中か）"),
    ]
}

pub fn run(c: &Conversations, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "agent.start" => {
            let a: StartArgs = parse(args)?;
            if !std::path::Path::new(&a.cwd).is_absolute() {
                return Err(CommandError::new(ErrorCode::InvalidArgs, format!("{} は絶対パスで書いてください", a.cwd)));
            }
            // 判定のときにパスを作業フォルダからの相対にするため、文脈に作業フォルダを入れる
            let mut context = if a.context.is_object() { a.context } else { json!({}) };
            context["cwd"] = json!(a.cwd);
            // shortcut: キーチェーンはまだ読まない（keychain: の値は渡さず、飛ばした名前を返す）。読むときは adapter で macOS のキーチェーンから
            let (skipped, env): (Vec<_>, Vec<_>) = a.env.into_iter().partition(|(_, v)| v.starts_with("keychain:"));
            let mut skipped: Vec<String> = skipped.into_iter().map(|(k, _)| k).collect();
            let mut mcp_servers = a.mcp_servers;
            for s in &mut mcp_servers {
                // MCP サーバーの環境変数も同じ（飛ばした名前は「サーバー名.変数名」で返す）
                let hidden: Vec<String> =
                    s.env.iter().filter(|(_, v)| v.starts_with("keychain:")).map(|(k, _)| k.clone()).collect();
                for k in hidden {
                    s.env.remove(&k);
                    skipped.push(format!("{}.{k}", s.name));
                }
            }
            let spec = AgentSpec { program: a.program, args: a.args, env, cwd: a.cwd.into(), mcp_servers };
            let started = c.start(&a.session, &spec, context).map_err(failed)?;
            Ok(json!({ "started": started, "skippedEnv": skipped }))
        }
        "agent.send" => {
            let a: SendArgs = parse(args)?;
            c.send(&a.session, &a.text).map_err(failed)?;
            Ok(Value::Null)
        }
        "agent.cancel" => {
            let a: SessionArgs = parse(args)?;
            c.cancel(&a.session).map_err(failed)?;
            Ok(Value::Null)
        }
        "agent.stop" => {
            let a: SessionArgs = parse(args)?;
            c.stop(&a.session).map_err(failed)?;
            Ok(Value::Null)
        }
        "agent.pending" => {
            let _: Empty = parse(args)?;
            Ok(json!(c.pending_list()))
        }
        "agent.answer" => {
            let a: AnswerArgs = parse(args)?;
            c.answer(a.id, a.allow).map_err(failed)?;
            Ok(Value::Null)
        }
        "agent.status" => {
            let _: Empty = parse(args)?;
            Ok(json!(c.status()))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は会話のコマンドではありません"))),
    }
}

fn parse<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))
}

fn failed(message: String) -> CommandError {
    CommandError::new(ErrorCode::Failed, message)
}
