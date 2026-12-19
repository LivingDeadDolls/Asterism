use std::collections::BTreeMap;

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
    event::Event,
};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::commands::{Empty, parse};

/// 作業場所（タスクか、プロジェクトそのもの）ごとのタブの配置。中身は画面（dockview）の JSON で、core は見ない。
pub type Layouts = BTreeMap<String, Value>;

/// `layout.save` の引数。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SaveArgs {
    /// ワークスペースの ID（タスクの ID、またはプロジェクトの `<名前>/@repo`）
    key: String,
    /// 画面のタブの配置（JSON のオブジェクト）
    layout: serde_json::Map<String, Value>,
}

/// `layout.forget` の引数。保存したレイアウトを削除し、初期配置に戻します。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct KeyArgs {
    key: String,
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

/// レイアウトのコマンド（画面が使う。パレットには出さない）。各ウィンドウが自分の配置を持つので、イベントは出さない。
pub(crate) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "layout.list".into(),
            title: "保存したレイアウトの一覧".into(),
            args: json!({ "type": "object", "additionalProperties": false }),
            when: None,
            hidden: true,
        },
        spec::<SaveArgs>("layout.save", "レイアウトを保存"),
        spec::<KeyArgs>("layout.forget", "保存したレイアウトを削除"),
    ]
}

pub(crate) fn run(layouts: &mut Layouts, id: &str, args: Value) -> Result<(Value, Vec<Event>), CommandError> {
    match id {
        "layout.list" => {
            let _: Empty = parse(args)?;
            Ok((json!(layouts), vec![]))
        }
        "layout.save" => {
            let a: SaveArgs = parse(args)?;
            layouts.insert(a.key, Value::Object(a.layout));
            Ok((Value::Null, vec![]))
        }
        "layout.forget" => {
            let a: KeyArgs = parse(args)?;
            layouts.remove(&a.key);
            Ok((Value::Null, vec![]))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は asterism-task のコマンドではありません"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_list_forget() {
        let mut l = Layouts::new();
        run(&mut l, "layout.save", json!({"key": "web-app/a", "layout": {"grid": 1}})).unwrap();
        run(&mut l, "layout.save", json!({"key": "web-app/@repo", "layout": {"grid": 2}})).unwrap();
        run(&mut l, "layout.forget", json!({"key": "web-app/a"})).unwrap();
        assert_eq!(run(&mut l, "layout.list", json!({})).unwrap().0, json!({"web-app/@repo": {"grid": 2}}));
        let err = run(&mut l, "layout.save", json!({"key": "k", "layout": [1]})).unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidArgs, "配置はオブジェクトだけ");
    }
}
