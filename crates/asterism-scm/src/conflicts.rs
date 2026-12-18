//! 衝突の解決のコマンド（`scm.resolve`・`scm.abort`・`scm.continue`）。merge・rebase・cherry-pick・revert の途中で使う。

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    commands::{absolute, failed, parse_args, relative},
    git::{ScmGit, Side},
    parse,
};

/// 衝突したファイルをどうするか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Take {
    /// こちらの版にする（もう片方の変更は消える）
    Ours,
    /// あちらの版にする（もう片方の変更は消える）
    Theirs,
    /// 今の作業ツリーのファイルを解決済みにする（`git add`）
    Mark,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ResolveArgs {
    /// 作業ツリーの一番上の絶対パス
    path: String,
    /// 衝突しているファイル（作業ツリーからの相対パス）
    file: String,
    take: Take,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct OperationArgs {
    /// 作業ツリーの一番上の絶対パス
    path: String,
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<ResolveArgs>(
            "scm.resolve",
            "衝突したファイルを、こちら（ours）かあちら（theirs）の版にするか、今のまま解決済みにする",
        ),
        spec::<OperationArgs>("scm.abort", "途中の merge・rebase・cherry-pick・revert を中止する"),
        spec::<OperationArgs>("scm.continue", "途中の merge・rebase・cherry-pick・revert を続ける"),
    ]
}

pub fn run(git: &dyn ScmGit, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "scm.resolve" => {
            let a: ResolveArgs = parse_args(args)?;
            let dir = absolute(&a.path)?;
            let file = relative(&a.file)?;
            // 衝突していないファイルを片方の版で上書きしない
            let conflict = parse::conflicts(&git.status(&dir).map_err(failed)?).into_iter().find(|c| c.path == file);
            let Some(conflict) = conflict else {
                return Err(CommandError::new(ErrorCode::InvalidArgs, format!("{file} は衝突していません")));
            };
            match a.take {
                Take::Mark => git.stage(&dir, &[conflict.path], true),
                Take::Ours => git.take_side(&dir, file, Side::Ours),
                Take::Theirs => git.take_side(&dir, file, Side::Theirs),
            }
            .map_err(failed)?;
            Ok(Value::Null)
        }
        id @ ("scm.abort" | "scm.continue") => {
            let a: OperationArgs = parse_args(args)?;
            let dir = absolute(&a.path)?;
            let Some(op) = git.operation(&dir).map_err(failed)? else {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    "途中の merge・rebase・cherry-pick・revert はありません",
                ));
            };
            git.finish(&dir, op, id == "scm.abort").map_err(failed)?;
            Ok(json!({ "operation": op }))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は衝突の解決のコマンドではありません"))),
    }
}
