use std::path::PathBuf;

use asterism_kernel::layer::Layer;
use serde_json::{Map, Value};

/// 設定を読む文脈（どのリポジトリ・タスクの階層まで見るか）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scope {
    pub repo: Option<PathBuf>,
    pub task: Option<String>,
    /// エージェント別の上書き（`agents.profiles.<名前>.overrides`）を重ねるエージェント
    pub agent: Option<String>,
    /// 使う設定プロファイル（省略すると profiles.toml の選択）
    pub profile: Option<String>,
}

/// `config profile` のサブコマンド。
#[derive(Debug, Clone, PartialEq)]
pub enum ProfileCmd {
    /// 一覧（今のものに *）
    List,
    /// 今のプロファイルを変える
    Use(String),
    /// そのプロファイルのファイル（TOML）を標準出力に出す
    Export(String),
    /// `--repo` のリポジトリに結び付ける（None で外す）
    Bind(Option<String>),
}
#[derive(Debug, Clone, PartialEq)]
pub enum Cli {
    Help,
    Version,
    /// アプリが起動しているか
    Status,
    /// コマンドの一覧（`--json` で引数のスキーマまで）
    Commands {
        json: bool,
    },
    Run {
        command: String,
        args: Value,
    },
    /// エージェントの TUI のフックから呼ばれる（stdin をアプリへ渡す）
    Hook {
        agent: String,
        event: String,
    },
    ConfigGet {
        key: String,
        scope: Scope,
    },
    /// `value` が None なら、その階層の値を消す（`--unset`）
    ConfigSet {
        key: String,
        value: Option<Value>,
        layer: Layer,
        scope: Scope,
    },
    ConfigValidate {
        scope: Scope,
    },
    ConfigSchema,
    ConfigProfile {
        cmd: ProfileCmd,
        scope: Scope,
    },
}

/// 使い方の誤り（終了コード 2）。
#[derive(Debug, Clone, PartialEq)]
pub struct UsageError(pub String);

/// 引数（プログラム名を除く）を読む。
pub fn parse(args: &[String]) -> Result<Cli, UsageError> {
    let err = |m: &str| Err(UsageError(m.into()));
    let (cmd, rest) = match args.split_first() {
        None => return Ok(Cli::Help),
        Some((c, r)) => (c.as_str(), r),
    };
    match cmd {
        "help" | "--help" | "-h" => Ok(Cli::Help),
        "--version" | "-V" | "version" => Ok(Cli::Version),
        "status" => no_more(rest).map(|_| Cli::Status),
        "commands" => match rest {
            [] => Ok(Cli::Commands { json: false }),
            [f] if f == "--json" => Ok(Cli::Commands { json: true }),
            _ => err("commands に渡せるのは --json だけです"),
        },
        "run" => {
            let Some((command, rest)) = rest.split_first() else {
                return err("run の後にコマンド ID を書いてください");
            };
            Ok(Cli::Run { command: command.clone(), args: run_args(rest)? })
        }
        "hook" => match rest {
            [agent, event] => Ok(Cli::Hook { agent: agent.clone(), event: event.clone() }),
            _ => err("hook の後にエージェントとイベントを書いてください（例: hook claude PermissionRequest）"),
        },
        "config" => parse_config(rest),
        other => err(&format!("知らないサブコマンドです: {other}")),
    }
}

fn no_more(rest: &[String]) -> Result<(), UsageError> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(UsageError(format!("余分な引数があります: {}", rest.join(" "))))
    }
}

/// `run` の引数: JSON のオブジェクト 1 つ（`'{"task":"a/b"}'`）か、`key=value` の並び。
/// value は JSON として読めればその値（数・真偽値・null）、読めなければ文字列。
fn run_args(rest: &[String]) -> Result<Value, UsageError> {
    if let [one] = rest
        && one.trim_start().starts_with('{')
    {
        return serde_json::from_str::<Value>(one)
            .ok()
            .filter(Value::is_object)
            .ok_or_else(|| UsageError(format!("引数の JSON をオブジェクトとして読めません: {one}")));
    }
    let mut map = Map::new();
    for kv in rest {
        let Some((k, v)) = kv.split_once('=') else {
            return Err(UsageError(format!("引数は key=value か JSON のオブジェクトで書いてください: {kv}")));
        };
        map.insert(k.to_string(), serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.to_string())));
    }
    Ok(Value::Object(map))
}

fn parse_config(rest: &[String]) -> Result<Cli, UsageError> {
    let Some((sub, rest)) = rest.split_first() else {
        return Err(UsageError("config の後に get / set / validate / schema を書いてください".into()));
    };
    let mut positional = vec![];
    let mut scope = Scope::default();
    let mut layer = Layer::Global;
    let mut unset = false;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut value =
            |name: &str| it.next().cloned().ok_or_else(|| UsageError(format!("{name} の後に値を書いてください")));
        match a.as_str() {
            // 画面と同じ絶対パスにそろえる（`.` のまま覚えると、別のリポジトリでも同じ結び付けが効く）
            "--repo" => scope.repo = Some(absolute_repo(&value("--repo")?)?),
            "--task" => scope.task = Some(value("--task")?),
            "--agent" => scope.agent = Some(value("--agent")?),
            "--profile" => scope.profile = Some(value("--profile")?),
            "--layer" => {
                layer = match value("--layer")?.as_str() {
                    "global" => Layer::Global,
                    "repo" => Layer::Repo,
                    "task" => Layer::Task,
                    l => return Err(UsageError(format!("--layer は global / repo / task のどれかです: {l}"))),
                }
            }
            "--unset" => unset = true,
            _ => positional.push(a.clone()),
        }
    }
    if scope.task.is_some() && scope.repo.is_none() {
        return Err(UsageError("--task には --repo も要ります（タスクの階層はリポジトリごと）".into()));
    }
    match (sub.as_str(), positional.as_slice(), unset) {
        ("get", [key], false) => Ok(Cli::ConfigGet { key: key.clone(), scope }),
        ("set", [key, v], false) => {
            let value = serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.clone()));
            Ok(Cli::ConfigSet { key: key.clone(), value: Some(value), layer, scope })
        }
        ("set", [key], true) => Ok(Cli::ConfigSet { key: key.clone(), value: None, layer, scope }),
        ("validate", [], false) => Ok(Cli::ConfigValidate { scope }),
        ("schema", [], false) => Ok(Cli::ConfigSchema),
        ("profile", rest, unset) => {
            let cmd =
                match (rest.iter().map(String::as_str).collect::<Vec<_>>().as_slice(), unset) {
                    ([] | ["list"], false) => ProfileCmd::List,
                    (["use", name], false) => ProfileCmd::Use(name.to_string()),
                    (["export", name], false) => ProfileCmd::Export(name.to_string()),
                    (["bind", name], false) => ProfileCmd::Bind(Some(name.to_string())),
                    (["bind"], true) => ProfileCmd::Bind(None),
                    _ => return Err(UsageError(
                        "config profile は list / use <名前> / export <名前> / bind <名前>|--unset --repo <パス> です"
                            .into(),
                    )),
                };
            if matches!(cmd, ProfileCmd::Bind(_)) && scope.repo.is_none() {
                return Err(UsageError("config profile bind には --repo が要ります".into()));
            }
            Ok(Cli::ConfigProfile { cmd, scope })
        }
        ("get" | "set" | "validate" | "schema", ..) => {
            Err(UsageError(format!("config {sub} の引数が違います（asterism help）")))
        }
        _ => Err(UsageError(format!("知らない config のサブコマンドです: {sub}"))),
    }
}

/// `--repo` のパスを絶対パスにする（今のフォルダから。`.`・末尾の `/` は文字の上で落とし、リンクはたどらない。`..` を含むときは在るフォルダとして実体を解く）
fn absolute_repo(path: &str) -> Result<PathBuf, UsageError> {
    let abs =
        std::path::absolute(path).map_err(|e| UsageError(format!("--repo のパスを決められません（{path}）: {e}")))?;
    // .. はリンクを解いた後でないと、文字の上で外すと別のフォルダになる（リンク/.. はリンク先の親）。在るフォルダとして解き、解けなければ断る
    if abs.components().any(|c| c == std::path::Component::ParentDir) {
        return std::fs::canonicalize(&abs)
            .map_err(|e| UsageError(format!("--repo の .. を含むパスを解けません（{path}）: {e}")));
    }
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            c => out.push(c),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn p(s: &str) -> Result<Cli, UsageError> {
        parse(&s.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn run_takes_key_values_or_a_json_object() {
        assert_eq!(
            p("run task.markDone task=web-app/a cleanup=worktree n=3 ok=true").unwrap(),
            Cli::Run {
                command: "task.markDone".into(),
                args: json!({"task": "web-app/a", "cleanup": "worktree", "n": 3, "ok": true})
            }
        );
        let one = parse(&["run".into(), "task.list".into(), r#"{"x": [1]}"#.into()]).unwrap();
        assert_eq!(one, Cli::Run { command: "task.list".into(), args: json!({"x": [1]}) });
        assert_eq!(p("run task.list").unwrap(), Cli::Run { command: "task.list".into(), args: json!({}) });
        assert!(p("run").is_err());
        assert_eq!(p("hook claude Stop").unwrap(), Cli::Hook { agent: "claude".into(), event: "Stop".into() });
        assert!(p("hook claude").is_err());
        assert!(p("run task.add oops").is_err());
    }

    #[test]
    fn a_relative_repo_becomes_absolute() {
        let Cli::ConfigGet { scope, .. } = p("config get x --repo ./sub/").unwrap() else { panic!() };
        assert_eq!(scope.repo.unwrap(), std::env::current_dir().unwrap().join("sub"));
        // .. を含むものは在るフォルダとして解く（無ければ断る）
        let here = std::env::current_dir().unwrap();
        let Cli::ConfigGet { scope, .. } = p("config get x --repo src/..").unwrap() else { panic!() };
        assert_eq!(scope.repo.unwrap(), here.canonicalize().unwrap(), "`..` も解く");
        assert!(p("config get x --repo no-such-dir/..").is_err());
    }

    #[test]
    fn config_subcommands_and_scopes() {
        assert_eq!(
            p("config set terminal.font_size 14 --layer repo --repo /r").unwrap(),
            Cli::ConfigSet {
                key: "terminal.font_size".into(),
                value: Some(json!(14)),
                layer: Layer::Repo,
                scope: Scope { repo: Some("/r".into()), task: None, agent: None, profile: None },
            }
        );
        assert_eq!(
            p("config set appearance.accent #ff0000").unwrap(),
            Cli::ConfigSet {
                key: "appearance.accent".into(),
                value: Some(json!("#ff0000")),
                layer: Layer::Global,
                scope: Scope::default()
            }
        );
        assert!(matches!(p("config set terminal.font_size --unset").unwrap(), Cli::ConfigSet { value: None, .. }));
        assert_eq!(p("config schema").unwrap(), Cli::ConfigSchema);
        assert!(p("config validate --task t").is_err(), "--task だけでは決まらない");
        assert!(p("config set a").is_err());
        assert!(p("config fly").is_err());
    }

    #[test]
    fn misc() {
        assert_eq!(p("").unwrap(), Cli::Help);
        assert_eq!(p("commands --json").unwrap(), Cli::Commands { json: true });
        assert!(p("commands --yaml").is_err());
        assert!(p("nope").is_err());
    }
}
