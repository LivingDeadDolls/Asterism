use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
    event::Event,
};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    commands::{Empty, parse},
    project::{Project, ProjectList},
};

/// `project.add` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddArgs {
    /// プロジェクトのフォルダ（絶対パス）
    root: String,
}

/// `project.remove` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RemoveArgs {
    /// プロジェクト名
    project: String,
}

/// `project.seed` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SeedArgs {
    projects: Vec<Project>,
}

fn spec<A: JsonSchema>(id: &str, title: &str, hidden: bool) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden }
}

/// プロジェクトのコマンドの説明。一覧が変わったら `ProjectsChanged` を出す（受け手は一覧を取り直す）。
pub(crate) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "project.list".into(),
            title: "プロジェクトの一覧".into(),
            args: json!({ "type": "object", "additionalProperties": false }),
            when: None,
            hidden: true,
        },
        // 画面からは、フォルダを選ぶ project.addFromFolder を使う
        spec::<AddArgs>("project.add", "プロジェクトを足す（フォルダを指定）", true),
        // 画面からは、確認を出す project.confirmRemove を使う
        spec::<RemoveArgs>("project.remove", "プロジェクトを一覧から外す（フォルダには触らない）", true),
        spec::<SeedArgs>("project.seed", "プロジェクトを一覧に載せる（知らない名前だけ。外したものは戻さない）", true),
    ]
}

/// 一覧（外したものを除く）が変わったときだけ `ProjectsChanged` を出す（seed で何も足さなければ出さない）。
pub(crate) fn run(list: &mut ProjectList, id: &str, args: Value) -> Result<(Value, Vec<Event>), CommandError> {
    let before = list.list();
    let value = run_inner(list, id, args)?;
    let events = if list.list() != before { vec![Event::ProjectsChanged] } else { vec![] };
    Ok((value, events))
}

fn run_inner(list: &mut ProjectList, id: &str, args: Value) -> Result<Value, CommandError> {
    let invalid = |m: String| CommandError::new(ErrorCode::InvalidArgs, m);
    match id {
        "project.list" => {
            let _: Empty = parse(args)?;
            Ok(json!(list.list()))
        }
        "project.add" => {
            let a: AddArgs = parse(args)?;
            // 末尾の / を落とす（/w/app と /w/app/ を別のプロジェクトにしない）。/ そのものはプロジェクトにしない
            let root = a.root.trim_end_matches('/');
            if !a.root.starts_with('/') || root.is_empty() {
                return Err(invalid(format!("root は / 以外の絶対パスで書く: {}", a.root)));
            }
            Ok(json!(list.add(root)))
        }
        "project.remove" => {
            let a: RemoveArgs = parse(args)?;
            if !list.remove(&a.project) {
                return Err(CommandError::new(ErrorCode::Failed, format!("プロジェクト `{}` がない", a.project)));
            }
            Ok(Value::Null)
        }
        "project.seed" => {
            let a: SeedArgs = parse(args)?;
            // 名前はタスクの ID の前半になるので、`/` を含めない
            if let Some(p) = a.projects.iter().find(|p| p.name.is_empty() || p.name.contains('/')) {
                return Err(invalid(format!("プロジェクト名に使えない: `{}`", p.name)));
            }
            list.seed(a.projects);
            Ok(Value::Null)
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("asterism-task は `{id}` を持っていない"))),
    }
}
