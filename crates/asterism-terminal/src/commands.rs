use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use std::time::Duration;

use crate::agent::Report;
use crate::{pty::SpawnSpec, terminals::Terminals};

/// `terminal.open` の引数。同じタスクとパネルで動いているターミナルがあれば、それに再接続します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct OpenArgs {
    /// タスクの ID（同じタスクとパネルなら、動いているターミナルに再接続するだけ）
    task: String,
    /// 画面のタブ（パネル）の ID
    panel: String,
    /// 作業フォルダ（絶対パス）
    cwd: String,
    /// 起動するプログラム（例: `/bin/zsh`）
    program: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default = "cols")]
    cols: u16,
    #[serde(default = "rows")]
    rows: u16,
    /// 新しく起動したときだけ実行するコマンド（再接続では実行しない）
    #[serde(default)]
    run: Option<String>,
    /// 追加する環境変数（エージェントのフックが使う `ASTERISM_CONTEXT` など）。`ASTERISM_TERMINAL`（このターミナルの ID）は常に入ります
    #[serde(default)]
    env: std::collections::BTreeMap<String, String>,
    /// 設定の文脈（リポジトリ・タスク・エージェント）。エージェントの状態の通知に載せ、フックには `ASTERISM_CONTEXT` で渡します
    #[serde(default)]
    context: Option<Value>,
    /// エージェントとして起動するときの、前面に出るコマンド名（例: `claude`）。agent.prompt は、前面がこれか claude・codex のときだけ送ります
    #[serde(default)]
    agent: Option<String>,
}

/// `terminal.agentReport` の引数。ターミナルで動くエージェントのフックからの報告で、エージェントの状態を変えます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReportArgs {
    /// ターミナルの ID（フックの環境変数 `ASTERISM_TERMINAL`）
    id: String,
    /// prompt（入力を受けた）/ permission（承認待ち）/ stop（ターンの終了）/ end（エージェントの終了）
    #[schemars(with = "String")]
    event: Report,
    /// 承認待ちの中身（例: `Edit README.md`）
    #[serde(default)]
    message: Option<String>,
}

fn cols() -> u16 {
    80
}
fn rows() -> u16 {
    24
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WriteArgs {
    id: String,
    /// 書き込む文字列（Enter は `\r`）
    data: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReadArgs {
    id: String,
    /// 末尾から何バイト読むか（省略すると 4096）
    #[serde(default)]
    max_bytes: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ResizeArgs {
    id: String,
    cols: u16,
    rows: u16,
}

/// `terminal.close` の引数。ID か、タスクとパネルで指定します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CloseArgs {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    task: Option<String>,
    #[serde(default)]
    panel: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TaskArgs {
    task: String,
}

/// 待つ時間の上限（1 時間）
const WAIT_MAX_MS: u64 = 60 * 60 * 1000;

/// `terminal.wait` の引数。呼んだ後の出力に pattern が出る・idleMs のあいだ出力が止まる・終了する・timeoutMs を過ぎる、のどれかで返ります。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct WaitArgs {
    id: String,
    /// 呼んだ後の出力にこの文字が出たら返る
    #[serde(default)]
    pattern: Option<String>,
    /// この時間（ミリ秒）出力が止まったら返る
    #[serde(default)]
    idle_ms: Option<u64>,
    /// 待つ時間の上限（ミリ秒。1 時間まで）
    timeout_ms: u64,
}

/// `agent.prompt` の引数。ターミナルで動いているエージェントの TUI に指示を送ります。返る turn を agent.wait に渡します。チャットの会話には agent.send を使います。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SendArgs {
    /// エージェントが動いているターミナルの ID
    terminal: String,
    /// 送る文（複数行でも 1 つの発言になる）
    text: String,
}

/// `agent.wait` の引数。ターンが終わる・承認待ちになる・エージェントが終了する・timeoutMs を過ぎる、のどれかで返ります。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AgentWaitArgs {
    terminal: String,
    /// このターンより後のターンが終わるまで待つ（agent.launch・agent.send が返した turn。省略すると今のターン）
    #[serde(default)]
    after_turn: Option<u64>,
    /// 待つ時間の上限（ミリ秒。1 時間まで）
    timeout_ms: u64,
}

/// `agent.targets` の引数。そのタスクでエージェントを起動した・エージェントが動いているターミナルを、送れないならその理由（承認待ち・承認待ちかを確かめられない・前面がエージェントでない）を添えて返します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TargetsArgs {
    task: String,
}

/// ID だけの引数。再開したときや、不要として閉じたときに呼びます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct IdArgs {
    id: String,
}

/// `terminal.saved` の引数。休止やアプリの終了で保存した、そのタスクとパネルの出力とエージェントのセッションを返します（無ければ null）。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SavedArgs {
    task: String,
    panel: String,
}

/// `terminal.which` の引数。ターミナルから起動できるコマンド（PATH にあるもの）だけを返します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WhichArgs {
    /// 確認するコマンドの名前（例: `["claude", "codex"]`）。`/` を含むものはそのパスを見ます
    commands: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

/// この crate のコマンド（画面と CLI が使う。パレットには出さない。画面の `terminal.new` とは別）。
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<OpenArgs>("terminal.open", "ターミナルを開く"),
        spec::<WriteArgs>("terminal.write", "ターミナルに書き込む"),
        spec::<ReadArgs>("terminal.read", "ターミナルの出力の末尾を読む"),
        spec::<ResizeArgs>("terminal.resize", "ターミナルのサイズを変更"),
        spec::<CloseArgs>("terminal.close", "ターミナルを停止"),
        spec::<TaskArgs>("terminal.ports", "待ち受け中のポート"),
        spec::<TaskArgs>("terminal.closeTask", "タスクのターミナルをすべて停止"),
        spec::<ReportArgs>("terminal.agentReport", "エージェントの状態を報告"),
        spec::<WhichArgs>("terminal.which", "使えるコマンドを確認"),
        spec::<IdArgs>("terminal.clearResumable", "「再開」を非表示にする"),
        spec::<WaitArgs>("terminal.wait", "ターミナルの出力を待つ"),
        spec::<SendArgs>("agent.prompt", "エージェントに指示を送る"),
        spec::<AgentWaitArgs>("agent.wait", "エージェントを待つ"),
        spec::<TargetsArgs>("agent.targets", "指示を送れるエージェントの一覧"),
        spec::<SavedArgs>("terminal.saved", "保存した出力を読む"),
        CommandSpec {
            id: "terminal.list".into(),
            title: "ターミナルの一覧".into(),
            args: json!({
                "type": "object",
                "description": "開いているターミナルを、前面のコマンドと動いている途中かを添えて返します。",
                "additionalProperties": false
            }),
            when: None,
            hidden: true,
        },
    ]
}

pub fn run(t: &Terminals, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "terminal.open" => {
            let a: OpenArgs = parse(args)?;
            if !std::path::Path::new(&a.cwd).is_absolute() {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("絶対パスで指定してください: {}", a.cwd),
                ));
            }
            let spec = SpawnSpec {
                cwd: a.cwd.into(),
                program: a.program,
                args: a.args,
                env: a
                    .env
                    .into_iter()
                    .chain(a.context.as_ref().map(|c| ("ASTERISM_CONTEXT".to_string(), c.to_string())))
                    .collect(),
                cols: a.cols,
                rows: a.rows,
            };
            let (id, created) = t.open(&a.task, &a.panel, &spec, a.run.as_deref()).map_err(failed)?;
            if let Some(context) = a.context {
                t.set_context(&id, context).map_err(failed)?;
            }
            if let (true, Some(agent)) = (created, a.agent) {
                t.set_launched_agent(&id, agent).map_err(failed)?;
            }
            // 前に動いていたエージェント（新しく起動したときに残した出力から。付け直しでも、閉じるまでは出す）
            Ok(json!({ "id": id, "created": created, "resumable": t.resumable(&id) }))
        }
        "terminal.agentReport" => {
            let a: ReportArgs = parse(args)?;
            t.report(&a.id, &a.event, a.message).map_err(failed)?;
            Ok(Value::Null)
        }
        "terminal.write" => {
            let a: WriteArgs = parse(args)?;
            t.write(&a.id, a.data.as_bytes()).map_err(failed)?;
            Ok(Value::Null)
        }
        "terminal.read" => {
            let a: ReadArgs = parse(args)?;
            Ok(json!(t.read(&a.id, a.max_bytes.unwrap_or(4096)).map_err(failed)?))
        }
        "terminal.resize" => {
            let a: ResizeArgs = parse(args)?;
            t.resize(&a.id, a.cols, a.rows).map_err(failed)?;
            Ok(Value::Null)
        }
        "terminal.close" => {
            let a: CloseArgs = parse(args)?;
            match (a.id, a.task, a.panel) {
                (Some(id), None, None) => t.close(&id).map_err(failed)?,
                (None, Some(task), Some(panel)) => t.close_panel(&task, &panel),
                _ => {
                    return Err(CommandError::new(
                        ErrorCode::InvalidArgs,
                        "id か、task と panel のどちらかで指定してください",
                    ));
                }
            }
            Ok(Value::Null)
        }
        "terminal.ports" => {
            let a: TaskArgs = parse(args)?;
            Ok(json!(t.ports(&a.task)))
        }
        "terminal.closeTask" => {
            let a: TaskArgs = parse(args)?;
            t.close_task(&a.task);
            Ok(Value::Null)
        }
        "terminal.list" => {
            let _: Empty = parse(args)?;
            Ok(json!(t.list()))
        }
        "terminal.wait" => {
            let a: WaitArgs = parse(args)?;
            let timeout = Duration::from_millis(a.timeout_ms.clamp(1, WAIT_MAX_MS));
            let idle = a.idle_ms.map(Duration::from_millis);
            Ok(json!(t.wait_output(&a.id, a.pattern.as_deref(), idle, timeout).map_err(failed)?))
        }
        "agent.prompt" => {
            let a: SendArgs = parse(args)?;
            let turn = t.turns(&a.terminal).map_err(failed)?;
            // 中の制御文字（貼り付けの終わりの合図など）は除く。残すと、その後ろが貼り付けではなく端末の入力になる
            let text: String = a.text.chars().filter(|c| matches!(c, '\n' | '\t') || !c.is_control()).collect();
            // 貼り付けとして送ってから、少し置いて Enter（同じ書き込みに入れると、貼り付けの途中として扱うエージェントがある）。
            // どちらも、前面がエージェントのときだけ書く（終わってシェルに戻っていたら、指示の文がコマンドとして実行される）
            t.write_to_agent(&a.terminal, format!("\x1b[200~{text}\x1b[201~").as_bytes(), true)
                .map_err(|e| failed(format!("{e}。送信していません")))?;
            std::thread::sleep(Duration::from_millis(150));
            // Enter の前は画面の文字を見ない（貼り付けた文が承認の画面の文を引用していると、自分の文で断るため）
            t.write_to_agent(&a.terminal, b"\r", false)
                .map_err(|e| failed(format!("{e}。文は貼り付けましたが、Enter は送っていません")))?;
            Ok(json!({ "turn": turn }))
        }
        "agent.targets" => {
            let a: TargetsArgs = parse(args)?;
            Ok(json!(t.prompt_targets(&a.task)))
        }
        "agent.wait" => {
            let a: AgentWaitArgs = parse(args)?;
            let after = match a.after_turn {
                Some(n) => n,
                None => t.turns(&a.terminal).map_err(failed)?,
            };
            let timeout = Duration::from_millis(a.timeout_ms.clamp(1, WAIT_MAX_MS));
            Ok(json!(t.wait_agent(&a.terminal, after, timeout).map_err(failed)?))
        }
        "terminal.clearResumable" => {
            let a: IdArgs = parse(args)?;
            t.clear_resumable(&a.id).map_err(failed)?;
            Ok(Value::Null)
        }
        "terminal.saved" => {
            let a: SavedArgs = parse(args)?;
            Ok(json!(t.saved(&a.task, &a.panel)))
        }
        "terminal.which" => {
            let a: WhichArgs = parse(args)?;
            Ok(json!(t.which(&a.commands)))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は asterism-terminal のコマンドではありません"))),
    }
}

fn parse<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))
}

fn failed(message: String) -> CommandError {
    CommandError::new(ErrorCode::Failed, message)
}
