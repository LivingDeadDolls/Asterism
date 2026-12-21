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
    git::{Operation, ScmGit, Side},
    parse,
};

/// 競合したファイルの解決のしかた。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Take {
    /// 現在（ours）のバージョンにする（もう片方の変更は失われる）
    Ours,
    /// 入力側（theirs）のバージョンにする（もう片方の変更は失われる）
    Theirs,
    /// 今の作業ツリーのファイルを解決済みにする（`git add`）
    Mark,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ResolveArgs {
    /// 作業ツリーの一番上の絶対パス
    path: String,
    /// 競合しているファイル（作業ツリーからの相対パス）
    file: String,
    take: Take,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct OperationArgs {
    /// 作業ツリーの一番上の絶対パス
    path: String,
    /// 確認した途中の操作。今の操作と違えば断る（確認を出したあとにターミナルで別の操作を始めていたら、それを中止しない）
    #[serde(default)]
    operation: Option<Operation>,
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<ResolveArgs>("scm.resolve", "競合を解決"),
        spec::<OperationArgs>("scm.abort", "マージ・rebase などを中止"),
        spec::<OperationArgs>("scm.continue", "マージ・rebase などを続行"),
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
                return Err(CommandError::new(ErrorCode::InvalidArgs, format!("{file} は競合していません")));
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
                    "途中のマージ・rebase・cherry-pick・revert はありません",
                ));
            };
            if let Some(want) = a.operation.filter(|w| *w != op) {
                return Err(CommandError::new(
                    ErrorCode::Failed,
                    format!(
                        "途中の操作（{}）が表示（{}）と異なります。最新の状態を確認してから、もう一度操作してください",
                        op.git_name(),
                        want.git_name()
                    ),
                ));
            }
            git.finish(&dir, op, id == "scm.abort").map_err(failed)?;
            Ok(json!({ "operation": op }))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は競合の解決のコマンドではありません"))),
    }
}
