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
    /// ID の後半（英小文字・数字・`-`）。重なれば番号を付けます。省略するとタスク名から作成します
    #[serde(default)]
    slug: Option<String>,
    /// 画面の付帯情報（JSON のオブジェクト。エージェント・起動の条件・Issue など）。core は中身を見ずに保存して返します
    #[serde(default)]
    meta: Option<serde_json::Map<String, Value>>,
}

/// slug に使えるのは英小文字・数字・`-` だけ（`/` や `@` は ID の区切りやリポジトリの作業場所と衝突する）。
fn valid_slug(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// 対象のタスクを 1 つ取るコマンドの引数。画面から呼ぶときは、省略すると今開いているタスクになります。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TaskArgs {
    /// タスクの ID（`<プロジェクト>/<slug>`）
    task: TaskId,
}

/// `task.markDone` の引数。クリーンアップを確認せずに対応済みにします。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MarkDoneArgs {
    /// タスクの ID
    task: TaskId,
    /// クリーンアップ。省略するとクリーンアップしません
    #[serde(default)]
    cleanup: Cleanup,
}

/// `task.move` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MoveArgs {
    /// 動かすタスク
    task: TaskId,
    /// 移動先のタスク（下へ動かすときはこの後ろ、上へは前）
    to: TaskId,
}

/// `task.setMeta` の引数。付帯情報のキーを 1 つ書き込みます（画面の PR の写しなど）。null を渡すと削除します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetMetaArgs {
    task: TaskId,
    /// 付帯情報のキー（例: `pr`）
    key: String,
    /// 書き込む値（null か省略で削除）。core は中身を見ません
    #[serde(default)]
    value: Value,
}

/// `task.editMetaList` の引数。付帯情報の配列を 1 件ずつ変えます（画面のレビューのメモ）。変えた後の配列を返します。
/// 配列を読んでから `task.setMeta` で書くと、その間にほかのウィンドウが書いた分を消すため、core の側で当てます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EditMetaListArgs {
    task: TaskId,
    /// 付帯情報のキー（例: `reviewNotes`）
    key: String,
    /// 足す要素（文字列の `id` を持つオブジェクト）。同じ `id` の要素があれば置き換えます
    #[serde(default)]
    put: Option<serde_json::Map<String, Value>>,
    /// 消す要素。中身まで等しい要素だけを消します（読んだ後にほかで書き換えられた要素は残します）
    #[serde(default)]
    remove: Vec<Value>,
}

/// `task.seed` の引数。一覧に無いタスクだけを追加します。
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
        spec::<AddArgs>("task.add", "タスクを追加"),
        // 画面のパレットでは、片付けを選べる task.confirmDone を出す
        CommandSpec { hidden: true, ..spec::<MarkDoneArgs>("task.markDone", "タスクを対応済みにする") },
        CommandSpec {
            when: Some("activeTask && taskDone".into()), ..spec::<TaskArgs>("task.reopen", "未対応に戻す")
        },
        spec::<MoveArgs>("task.move", "タスクを並べ替える"),
        CommandSpec { hidden: true, ..spec::<TaskArgs>("task.remove", "タスクを一覧から削除") },
        CommandSpec { hidden: true, ..spec::<SeedArgs>("task.seed", "タスクを取り込む") },
        CommandSpec { hidden: true, ..spec::<SetMetaArgs>("task.setMeta", "タスクの付帯情報を設定") },
        CommandSpec {
            hidden: true, ..spec::<EditMetaListArgs>("task.editMetaList", "タスクの付帯情報の一覧を変更")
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
    let unknown = |UnknownTask(t)| CommandError::new(ErrorCode::Failed, format!("タスク `{t}` が見つかりません"));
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
                    format!("slug `{s}` には英小文字・数字・- だけを使ってください"),
                ));
            }
            if !state.projects.list().iter().any(|p| p.name == a.project) {
                return Err(CommandError::new(
                    ErrorCode::Failed,
                    format!("プロジェクト `{}` が見つかりません", a.project),
                ));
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
        "task.editMetaList" => {
            let a: EditMetaListArgs = parse(args)?;
            if a.put.as_ref().is_some_and(|p| !p.get("id").is_some_and(Value::is_string)) {
                return Err(CommandError::new(ErrorCode::InvalidArgs, "put には文字列の id を付けてください"));
            }
            let list = board.edit_meta_list(&a.task, &a.key, a.put.map(Value::Object), &a.remove).map_err(unknown)?;
            Ok((json!(list), vec![Event::TaskMetaChanged { task: a.task }]))
        }
        "task.seed" => {
            let a: SeedArgs = parse(args)?;
            Ok((Value::Null, board.seed(a.tasks)))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は asterism-task のコマンドではありません"))),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Empty {}

/// 引数を型に読む。これが引数の検証になる（スキーマは説明として出すだけ）。null は `{}` と同じ。
pub(crate) fn parse<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    let args = if args.is_null() { json!({}) } else { args };
    serde_json::from_value(args)
        .map_err(|e| CommandError::new(ErrorCode::InvalidArgs, format!("引数が正しくありません: {e}")))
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
    fn edit_meta_list_changes_one_item_and_keeps_what_others_wrote() {
        let mut b = web();
        run(&mut b, "task.add", json!({"project": "web", "title": "a", "meta": {"agent": "codex"}})).unwrap();
        let edit = |b: &mut State, a: Value| run(b, "task.editMetaList", a).map(|(v, _)| v);
        let n1 = json!({"id": "n1", "text": "直す"});
        let n2 = json!({"id": "n2", "text": "消す"});
        // 2 つのウィンドウが、それぞれ相手の分を知らずに 1 件ずつ足す
        edit(&mut b, json!({"task": "web/a", "key": "notes", "put": n1})).unwrap();
        let (_, events) =
            run(&mut b, "task.editMetaList", json!({"task": "web/a", "key": "notes", "put": n2})).unwrap();
        assert_eq!(events, [Event::TaskMetaChanged { task: TaskId("web/a".into()) }]);
        let n1b = json!({"id": "n1", "text": "直す（追記）"});
        assert_eq!(edit(&mut b, json!({"task": "web/a", "key": "notes", "put": n1b})).unwrap(), json!([n1b, n2]));
        // 送った時点の n1 を消しても、その後に書き換えた n1 は残す
        assert_eq!(edit(&mut b, json!({"task": "web/a", "key": "notes", "remove": [n1, n2]})).unwrap(), json!([n1b]));
        edit(&mut b, json!({"task": "web/a", "key": "notes", "remove": [n1b]})).unwrap();
        let (list, _) = run(&mut b, "task.list", json!({})).unwrap();
        assert_eq!(list[0]["meta"], json!({"agent": "codex"}), "空になったらキーごと消す");
        // 前の版が配列でない値を書いていても落ちない
        run(&mut b, "task.setMeta", json!({"task": "web/a", "key": "notes", "value": "x"})).unwrap();
        assert_eq!(edit(&mut b, json!({"task": "web/a", "key": "notes", "put": n2})).unwrap(), json!([n2]));
        let err = edit(&mut b, json!({"task": "web/a", "key": "notes", "put": {"text": "id なし"}})).unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidArgs);
        assert!(edit(&mut b, json!({"task": "web/zzz", "key": "notes", "put": n2})).is_err());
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
