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

/// プロジェクトのコマンドの説明。プロジェクトの変更はイベントを出さない（画面は自分で一覧を取り直す）。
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

pub(crate) fn run(list: &mut ProjectList, id: &str, args: Value) -> Result<(Value, Vec<Event>), CommandError> {
    let invalid = |m: String| CommandError::new(ErrorCode::InvalidArgs, m);
    match id {
        "project.list" => {
            let _: Empty = parse(args)?;
            Ok((json!(list.list()), vec![]))
        }
        "project.add" => {
            let a: AddArgs = parse(args)?;
            if !a.root.starts_with('/') {
                return Err(invalid(format!("root は絶対パスで書く: {}", a.root)));
            }
            Ok((json!(list.add(&a.root)), vec![]))
        }
        "project.remove" => {
            let a: RemoveArgs = parse(args)?;
            if !list.remove(&a.project) {
                return Err(CommandError::new(ErrorCode::Failed, format!("プロジェクト `{}` がない", a.project)));
            }
            Ok((Value::Null, vec![]))
        }
        "project.seed" => {
            let a: SeedArgs = parse(args)?;
            // 名前はタスクの ID の前半になるので、`/` を含めない
            if let Some(p) = a.projects.iter().find(|p| p.name.is_empty() || p.name.contains('/')) {
                return Err(invalid(format!("プロジェクト名に使えない: `{}`", p.name)));
            }
            list.seed(a.projects);
            Ok((Value::Null, vec![]))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("asterism-task は `{id}` を持っていない"))),
    }
}
