use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
    event::{Cleanup, Event, TaskSummary},
    id::TaskId,
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{board::UnknownTask, layout_commands, project_commands, state::State};

/// `task.add` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddArgs {
    /// プロジェクト名
    project: String,
    /// タスク名
    title: String,
    /// ID の後半（英小文字・数字・`-`）。重なれば番号を付ける。省略するとタスク名から作る
    #[serde(default)]
    slug: Option<String>,
    /// 画面の付帯情報（JSON のオブジェクト。エージェント・起動の条件・Issue など）。core は中身を見ずに保存して返す
    #[serde(default)]
    meta: Option<serde_json::Map<String, Value>>,
}

/// slug に使えるのは英小文字・数字・`-` だけ（`/` や `@` は ID の区切りやリポジトリの作業場所と衝突する）。
fn valid_slug(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// 対象のタスクを 1 つ取るコマンドの引数（画面から呼ぶときは省くと今開いているタスク）。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TaskArgs {
    /// タスクの ID（`<プロジェクト>/<slug>`）
    task: TaskId,
}

/// `task.markDone` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MarkDoneArgs {
    /// タスクの ID
    task: TaskId,
    /// 片付け。省略すると片付けない
    #[serde(default)]
    cleanup: Cleanup,
}

/// `task.move` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MoveArgs {
    /// 動かすタスク
    task: TaskId,
    /// この位置へ（下へ動かすときはこの後ろ、上へは前）
    to: TaskId,
}

/// `task.setMeta` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetMetaArgs {
    task: TaskId,
    /// 付帯情報のキー（例: `pr`）
    key: String,
    /// 書く値（null か省略で消す）。core は中身を見ない
    #[serde(default)]
    value: Value,
}

/// `task.seed` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SeedArgs {
    tasks: Vec<TaskSummary>,
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: false }
}

/// 引数を取らないコマンドのスキーマ。
fn no_args() -> Value {
    json!({ "type": "object", "additionalProperties": false })
}

/// この crate が差し出すコマンドの説明。`when` と `hidden` はパレットとキー割り当てのためのもので、
/// CLI などから直接実行するときは見ない。
pub fn specs() -> Vec<CommandSpec> {
    vec![
        // 一覧は CLI と画面の写しのためのもの。パレットには出さない
        CommandSpec {
            id: "task.list".into(), title: "タスクの一覧".into(), args: no_args(), when: None, hidden: true
        },
        spec::<AddArgs>("task.add", "タスクを足す"),
        // 画面のパレットでは、片付けを選べる task.confirmDone を出す
        CommandSpec {
            hidden: true,
            ..spec::<MarkDoneArgs>("task.markDone", "タスクを対応済みにする（片付けを聞かない）")
        },
        CommandSpec {
            when: Some("activeTask && taskDone".into()),
            ..spec::<TaskArgs>("task.reopen", "対応済みを取り消す")
        },
        spec::<MoveArgs>("task.move", "タスクを並べ替える"),
        CommandSpec {
            hidden: true,
            ..spec::<TaskArgs>("task.remove", "タスクを一覧から消す（ワークツリーとブランチは残す）")
        },
        CommandSpec {
            hidden: true, ..spec::<SeedArgs>("task.seed", "タスクを一覧に載せる（知らないものだけ）")
        },
        CommandSpec {
            hidden: true,
            ..spec::<SetMetaArgs>(
                "task.setMeta",
                "タスクの付帯情報の 1 つのキーを書く（null で消す。画面の PR の写しなど）",
            )
        },
    ]
    .into_iter()
    .chain(project_commands::specs())
    .chain(layout_commands::specs())
    .collect()
}

/// コマンドを実行し、結果と、配るべきイベントを返す。`project.*` はプロジェクトの一覧へ回す。
pub fn run(state: &mut State, id: &str, args: Value) -> Result<(Value, Vec<Event>), CommandError> {
    if id.starts_with("project.") {
        return project_commands::run(&mut state.projects, id, args);
    }
    if id.starts_with("layout.") {
        return layout_commands::run(&mut state.layouts, id, args);
    }
    let board = &mut state.tasks;
    let unknown = |UnknownTask(t)| CommandError::new(ErrorCode::Failed, format!("タスク `{t}` がない"));
    match id {
        "task.list" => {
            let _: Empty = parse(args)?;
            Ok((json!(board.list()), vec![]))
        }
        "task.add" => {
            let a: AddArgs = parse(args)?;
            if let Some(s) = a.slug.as_deref().filter(|s| !valid_slug(s)) {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("slug `{s}` には英小文字・数字・- だけを使う"),
                ));
            }
            if !state.projects.list().iter().any(|p| p.name == a.project) {
                return Err(CommandError::new(ErrorCode::Failed, format!("プロジェクト `{}` がない", a.project)));
            }
            let (task, e) =
                board.add(&a.project, &a.title, a.slug.as_deref(), a.meta.map_or(Value::Null, Value::Object));
            Ok((json!(task), vec![e]))
        }
        "task.markDone" => {
            let a: MarkDoneArgs = parse(args)?;
            Ok((Value::Null, vec![board.mark_done(&a.task, a.cleanup).map_err(unknown)?]))
        }
        "task.remove" => {
            let a: TaskArgs = parse(args)?;
            Ok((Value::Null, vec![board.remove(&a.task).map_err(unknown)?]))
        }
        "task.reopen" => {
            let a: TaskArgs = parse(args)?;
            Ok((Value::Null, vec![board.reopen(&a.task).map_err(unknown)?]))
        }
        "task.move" => {
            let a: MoveArgs = parse(args)?;
            Ok((Value::Null, board.move_task(&a.task, &a.to).map_err(unknown)?.into_iter().collect()))
        }
        "task.setMeta" => {
            let a: SetMetaArgs = parse(args)?;
            board.set_meta(&a.task, &a.key, a.value).map_err(unknown)?;
            // ほかのウィンドウにも知らせる（ワークツリーに移した後の起動の条件を、古いまま使わないように）
            Ok((Value::Null, vec![Event::TaskMetaChanged { task: a.task }]))
        }
        "task.seed" => {
            let a: SeedArgs = parse(args)?;
            Ok((Value::Null, board.seed(a.tasks)))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("asterism-task は `{id}` を持っていない"))),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Empty {}

/// 引数を型に読む。これが引数の検証になる（スキーマは説明として出すだけ）。null は `{}` と同じ。
pub(crate) fn parse<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    let args = if args.is_null() { json!({}) } else { args };
    serde_json::from_value(args)
        .map_err(|e| CommandError::new(ErrorCode::InvalidArgs, format!("引数が正しくない: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spec_is_runnable_and_namespaced() {
        let mut b = State::default();
        for s in specs() {
            assert!(["task.", "project.", "layout."].iter().any(|p| s.id.starts_with(p)), "{}", s.id);
            let err = run(&mut b, &s.id, json!({"bogus": 1})).unwrap_err();
            assert_eq!(err.code, ErrorCode::InvalidArgs, "{} は知らない引数を拒む", s.id);
        }
    }

    #[test]
    fn project_add_drops_a_trailing_slash_and_refuses_the_root_folder() {
        let mut b = State::default();
        let (first, _) = run(&mut b, "project.add", json!({"root": "/w/app"})).unwrap();
        let (again, _) = run(&mut b, "project.add", json!({"root": "/w/app/"})).unwrap();
        assert_eq!((first["name"].as_str(), again["root"].as_str()), (Some("app"), Some("/w/app")));
        assert_eq!(b.projects.list().len(), 1);
        assert_eq!(run(&mut b, "project.add", json!({"root": "/"})).unwrap_err().code, ErrorCode::InvalidArgs);
    }

    /// プロジェクト web（/w/web）だけがある状態
    fn web() -> State {
        let mut b = State::default();
        run(&mut b, "project.add", json!({"root": "/w/web"})).unwrap();
        b
    }

    #[test]
    fn task_add_refuses_a_project_that_is_not_there() {
        let mut b = web();
        let err = run(&mut b, "task.add", json!({"project": "api", "title": "x"})).unwrap_err();
        assert_eq!(err.code, ErrorCode::Failed);
        assert!(b.tasks.list().is_empty());
    }

    #[test]
    fn mark_done_via_json() {
        let mut b = web();
        let (task, _) = run(&mut b, "task.add", json!({"project": "web", "title": "Fix login"})).unwrap();
        assert_eq!(task["id"], "web/fix-login");
        let (_, events) =
            run(&mut b, "task.markDone", json!({"task": "web/fix-login", "cleanup": "worktree"})).unwrap();
        assert_eq!(
            events,
            [Event::TaskMarkedDone { task: TaskId("web/fix-login".into()), cleanup: Cleanup::Worktree }]
        );
        let (list, _) = run(&mut b, "task.list", Value::Null).unwrap();
        assert_eq!(list[0]["done"], true);
    }

    #[test]
    fn add_takes_a_checked_slug_and_core_resolves_clashes() {
        let mut b = web();
        let add = |b: &mut State, slug: &str| run(b, "task.add", json!({"project": "web", "title": "x", "slug": slug}));
        assert_eq!(add(&mut b, "issue-142").unwrap().0["id"], "web/issue-142");
        assert_eq!(add(&mut b, "issue-142").unwrap().0["id"], "web/issue-142-2");
        for bad in ["a/b", "@repo", "API", ""] {
            assert_eq!(add(&mut b, bad).unwrap_err().code, ErrorCode::InvalidArgs, "{bad}");
        }
    }

    #[test]
    fn set_meta_tells_other_windows() {
        let mut b = web();
        run(&mut b, "task.add", json!({"project": "web", "title": "a"})).unwrap();
        let (_, events) = run(&mut b, "task.setMeta", json!({"task": "web/a", "key": "pr", "value": 1})).unwrap();
        assert_eq!(events, [Event::TaskMetaChanged { task: TaskId("web/a".into()) }]);
    }

    #[test]
    fn remove_drops_the_task_its_done_mark_and_meta() {
        let mut b = web();
        run(&mut b, "task.add", json!({"project": "web", "title": "a", "meta": {"agent": "codex"}})).unwrap();
        run(&mut b, "task.add", json!({"project": "web", "title": "b"})).unwrap();
        run(&mut b, "task.markDone", json!({"task": "web/a"})).unwrap();
        let (_, events) = run(&mut b, "task.remove", json!({"task": "web/a"})).unwrap();
        assert_eq!(events, [Event::TaskRemoved { task: TaskId("web/a".into()) }]);
        let (list, _) = run(&mut b, "task.list", json!({})).unwrap();
        assert_eq!(list.as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect::<Vec<_>>(), ["web/b"]);
        let (again, _) = run(&mut b, "task.add", json!({"project": "web", "title": "a"})).unwrap();
        assert_eq!(again["id"], "web/a-2", "消したタスクの ID は使い回さない（前の会話を引き継がない）");
        let (list, _) = run(&mut b, "task.list", json!({})).unwrap();
        assert!(
            list[1].get("meta").is_none() && list[1]["done"] == false,
            "足し直しても前の付帯情報と対応済みは残らない"
        );
        assert!(run(&mut b, "task.remove", json!({"task": "web/zzz"})).is_err());
    }

    #[test]
    fn set_meta_writes_and_removes_one_key() {
        let mut b = web();
        run(&mut b, "task.add", json!({"project": "web", "title": "a", "meta": {"agent": "codex"}})).unwrap();
        let pr = json!({"number": 1, "url": "u", "state": "open"});
        run(&mut b, "task.setMeta", json!({"task": "web/a", "key": "pr", "value": pr})).unwrap();
        let (list, _) = run(&mut b, "task.list", json!({})).unwrap();
        assert_eq!(list[0]["meta"], json!({"agent": "codex", "pr": pr}));
        run(&mut b, "task.setMeta", json!({"task": "web/a", "key": "pr", "value": null})).unwrap();
        run(&mut b, "task.setMeta", json!({"task": "web/a", "key": "agent"})).unwrap();
        let (list, _) = run(&mut b, "task.list", json!({})).unwrap();
        assert!(list[0].get("meta").is_none(), "空になったら付帯情報ごと消す");
        assert!(run(&mut b, "task.setMeta", json!({"task": "web/zzz", "key": "pr", "value": 1})).is_err());
    }

    #[test]
    fn add_keeps_the_screens_meta_and_list_returns_it() {
        let mut b = web();
        let meta = json!({"agent": "codex", "launch": {"model": "x"}, "issues": [{"number": 1}]});
        run(&mut b, "task.add", json!({"project": "web", "title": "a", "meta": meta})).unwrap();
        run(&mut b, "task.add", json!({"project": "web", "title": "b"})).unwrap();
        let (list, _) = run(&mut b, "task.list", json!({})).unwrap();
        assert_eq!(list[0]["meta"], meta);
        assert!(list[1].get("meta").is_none(), "付帯情報のないタスクには meta を出さない");
        let err = run(&mut b, "task.add", json!({"project": "web", "title": "c", "meta": [1]})).unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidArgs, "meta はオブジェクトだけ");
    }

    #[test]
    fn missing_task_is_a_failure_not_a_panic() {
        let mut b = web();
        let err = run(&mut b, "task.reopen", json!({"task": "web/none"})).unwrap_err();
        assert_eq!(err.code, ErrorCode::Failed);
    }

    #[test]
    fn args_schema_lists_required_fields() {
        let s = specs().into_iter().find(|s| s.id == "task.markDone").unwrap();
        assert_eq!(s.args["required"], json!(["task"]));
    }
}
