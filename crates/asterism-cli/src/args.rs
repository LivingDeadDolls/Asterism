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
    /// 環境変数のうち `keychain:<名前>` の値をキーチェーンから読んで入れ替え、プログラムを起動する（MCP サーバーの起動に使う）
    SecretExec {
        program: String,
        args: Vec<String>,
    },
    /// 標準入力の 1 行を、キーチェーンの `<名前>` に書く
    SecretSet {
        name: String,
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
                return err("run の後にコマンド ID を指定してください");
            };
            Ok(Cli::Run { command: command.clone(), args: run_args(rest)? })
        }
        "hook" => match rest {
            [agent, event] => Ok(Cli::Hook { agent: agent.clone(), event: event.clone() }),
            _ => err("hook の後にエージェントとイベントを指定してください（例: hook claude PermissionRequest）"),
        },
        "config" => parse_config(rest),
        "secret" => match rest {
            [sub, rest @ ..] if sub == "exec" => {
                let rest = rest.strip_prefix(&["--".to_string()]).unwrap_or(rest);
                match rest.split_first() {
                    Some((program, args)) => Ok(Cli::SecretExec { program: program.clone(), args: args.to_vec() }),
                    None => err("secret exec の後に起動するコマンドを指定してください"),
                }
            }
            [sub, name] if sub == "set" => Ok(Cli::SecretSet { name: name.clone() }),
            _ => err("secret の後には exec -- <コマンド> か set <名前> を指定してください"),
        },
        other => err(&format!("不明なサブコマンドです: {other}")),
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
            .ok_or_else(|| UsageError(format!("引数の JSON をオブジェクトとして読み取れません: {one}")));
    }
    let mut map = Map::new();
    for kv in rest {
        let Some((k, v)) = kv.split_once('=') else {
            return Err(UsageError(format!("引数は key=value か JSON のオブジェクトで指定してください: {kv}")));
        };
        map.insert(k.to_string(), serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.to_string())));
    }
    Ok(Value::Object(map))
}

fn parse_config(rest: &[String]) -> Result<Cli, UsageError> {
    let Some((sub, rest)) = rest.split_first() else {
        return Err(UsageError("config の後に get / set / validate / schema を指定してください".into()));
    };
    let mut positional = vec![];
    let mut scope = Scope::default();
    let mut layer = Layer::Global;
    let mut unset = false;
    let mut layer_given = false;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut value =
            |name: &str| it.next().cloned().ok_or_else(|| UsageError(format!("{name} の後に値を指定してください")));
        match a.as_str() {
            // 画面と同じ絶対パスにそろえる（`.` のまま覚えると、別のリポジトリでも同じ結び付けが効く）
            "--repo" => scope.repo = Some(absolute_repo(&value("--repo")?)?),
            "--task" => scope.task = Some(value("--task")?),
            "--agent" => scope.agent = Some(value("--agent")?),
            "--profile" => scope.profile = Some(value("--profile")?),
            "--layer" => {
                layer_given = true;
                layer = match value("--layer")?.as_str() {
                    "global" => Layer::Global,
                    "repo" => Layer::Repo,
                    "task" => Layer::Task,
                    l => {
                        return Err(UsageError(format!(
                            "--layer には global / repo / task のどれかを指定してください: {l}"
                        )));
                    }
                }
            }
            "--unset" => unset = true,
            _ => positional.push(a.clone()),
        }
    }
    if scope.task.is_some() && scope.repo.is_none() {
        return Err(UsageError("--task には --repo も必要です（タスクの階層はリポジトリごとにあるため）".into()));
    }
    // フォルダ名からはプロジェクトが決まらない（同じフォルダ名のプロジェクトは web-app-2 のように名前が変わる）
    if scope.task.as_deref().is_some_and(|t| !t.split_once('/').is_some_and(|(p, s)| !p.is_empty() && !s.is_empty())) {
        return Err(UsageError(
            "--task にはタスクの ID（<プロジェクト>/<slug>。例: web-app/fix-login。Asterism のターミナルでは $ASTERISM_TASK）を指定してください".into(),
        ));
    }
    // 効かない引数を黙って受けない（書く階層を選んだつもりで、別の場所を読み書きしないように）
    if layer_given && sub != "set" {
        return Err(UsageError("--layer は config set でのみ使えます".into()));
    }
    match (sub.as_str(), positional.as_slice(), unset) {
        ("get", [key], false) => Ok(Cli::ConfigGet { key: key.clone(), scope }),
        ("set", [key, v], false) => match serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.clone())) {
            // null を書くと、黙ってその値を消す（分類なら中身を全部消す）ことになるので、--unset を使わせる
            Value::Null => Err(UsageError("null は指定できません。削除するときは --unset を使ってください".into())),
            value => Ok(Cli::ConfigSet { key: key.clone(), value: Some(value), layer, scope }),
        },
        ("set", [key], true) => Ok(Cli::ConfigSet { key: key.clone(), value: None, layer, scope }),
        ("validate", [], false) => Ok(Cli::ConfigValidate { scope }),
        ("schema", [], false) if scope == Scope::default() => Ok(Cli::ConfigSchema),
        ("profile", rest, unset) => {
            let cmd =
                match (rest.iter().map(String::as_str).collect::<Vec<_>>().as_slice(), unset) {
                    ([] | ["list"], false) => ProfileCmd::List,
                    (["use", name], false) => ProfileCmd::Use(name.to_string()),
                    (["export", name], false) => ProfileCmd::Export(name.to_string()),
                    (["bind", name], false) => ProfileCmd::Bind(Some(name.to_string())),
                    (["bind"], true) => ProfileCmd::Bind(None),
                    _ => return Err(UsageError(
                        "config profile の後には list / use <名前> / export <名前> / bind <名前>|--unset --repo <パス> を指定してください"
                            .into(),
                    )),
                };
            if matches!(cmd, ProfileCmd::Bind(_)) && scope.repo.is_none() {
                return Err(UsageError("config profile bind には --repo が必要です".into()));
            }
            Ok(Cli::ConfigProfile { cmd, scope })
        }
        ("get" | "set" | "validate" | "schema", ..) => {
            Err(UsageError(format!("config {sub} の引数が正しくありません（asterism help で確認できます）")))
        }
        _ => Err(UsageError(format!("不明な config のサブコマンドです: {sub}"))),
    }
}

/// `--repo` のパスを絶対パスにする（今のフォルダから。`.`・末尾の `/` は文字の上で落とし、リンクはたどらない。
/// `..` は、直前の要素がリンクのときだけ実体を解いてから 1 つ上がる。画面と同じ書かれたままの形にそろえ、結び付けのキーをずらさない）
fn absolute_repo(path: &str) -> Result<PathBuf, UsageError> {
    let abs =
        std::path::absolute(path).map_err(|e| UsageError(format!("--repo のパスを解決できません（{path}）: {e}")))?;
    let unresolvable =
        |e: std::io::Error| UsageError(format!("--repo の .. を含むパスを解決できません（{path}）: {e}"));
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            std::path::Component::ParentDir => {
                // リンク/.. はリンク先の親なので、文字の上で外すと別のフォルダになる。在るフォルダとして見る（無ければ断る）
                if std::fs::symlink_metadata(&out).map_err(unresolvable)?.file_type().is_symlink() {
                    out = std::fs::canonicalize(&out).map_err(unresolvable)?;
                }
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
        // .. を含むものは在るフォルダとして見る（無ければ断る）。リンクを通らない .. は書かれたままの形
        let here = std::env::current_dir().unwrap();
        let Cli::ConfigGet { scope, .. } = p("config get x --repo src/..").unwrap() else { panic!() };
        assert_eq!(scope.repo.unwrap(), here, "`..` も解く");
        assert!(p("config get x --repo no-such-dir/..").is_err());
        // リンク/.. はリンク先の親
        let t = tempfile::tempdir().unwrap();
        let (real, link) = (t.path().join("a/real"), t.path().join("link"));
        std::fs::create_dir_all(&real).unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let arg = format!("{}/..", link.display());
        let Cli::ConfigGet { scope, .. } =
            parse(&["config".into(), "get".into(), "x".into(), "--repo".into(), arg]).unwrap()
        else {
            panic!()
        };
        assert_eq!(scope.repo.unwrap(), t.path().join("a").canonicalize().unwrap());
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
        for task in ["fix", "/fix", "web-app/"] {
            assert!(p(&format!("config validate --repo /r --task {task}")).is_err(), "{task}: タスクの ID でない");
        }
        assert!(p("config validate --repo /r --task web-app-2/fix").is_ok());
        assert!(p("config set a").is_err());
        assert!(p("config fly").is_err());
        // 効かない引数・null は断る
        assert!(p("config set terminal.font_size null").is_err());
        assert!(p("config get terminal.font_size --layer repo").is_err());
        assert!(p("config schema --repo /r").is_err());
    }

    #[test]
    fn misc() {
        assert_eq!(p("").unwrap(), Cli::Help);
        assert_eq!(p("commands --json").unwrap(), Cli::Commands { json: true });
        assert!(p("commands --yaml").is_err());
        assert!(p("nope").is_err());
    }

    #[test]
    fn secret_exec_takes_the_command_after_the_double_dash() {
        assert_eq!(
            p("secret exec -- npx -y --x").unwrap(),
            Cli::SecretExec { program: "npx".into(), args: vec!["-y".into(), "--x".into()] }
        );
        assert_eq!(p("secret exec node").unwrap(), Cli::SecretExec { program: "node".into(), args: vec![] });
        assert!(p("secret exec --").is_err());
        assert_eq!(p("secret set gh").unwrap(), Cli::SecretSet { name: "gh".into() });
        assert!(p("secret set").is_err());
        assert!(p("secret get gh").is_err());
    }
}
