//! 作業ツリーのファイルを作る・名前を変えるコマンド（`scm.create`・`scm.rename`。エクスプローラーの右クリック）。
//! 字面で外を指すパス（`..`・絶対パス・`.git`）はここで断り、リンクをたどって外に出ないかは adapter が確かめる。

use std::path::Path;

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use serde_json::Value;

use crate::commands::{absolute, failed, parse_args, relative};

/// ファイルを作る・名前を変える口。`dir` は作業ツリーの一番上。どの操作も、すでにあるものを上書きしない。
/// 途中のフォルダ（`file` の親・`from` と `to` の親）がリンクなら断る（リンクの先が作業ツリーの外のことがあるため）。
pub trait TreeFiles: Send + Sync {
    /// 空のファイル（`folder` なら空のフォルダ）を作る。親のフォルダは、もうあること
    fn create(&self, dir: &Path, file: &str, folder: bool) -> Result<(), String>;
    /// 名前を変える（別のフォルダへ移してもよい）。大文字小文字だけの違いは、同じものとして変えられる
    fn rename(&self, dir: &Path, from: &str, to: &str) -> Result<(), String>;
}

/// `scm.create` の引数。作業ツリーに空のファイルかフォルダを作成します（すでにあれば失敗します）。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateArgs {
    /// 作業ツリーの一番上の絶対パス
    path: String,
    /// 作業ツリーからの相対パス
    file: String,
    /// フォルダを作成する
    #[serde(default)]
    folder: bool,
}

/// `scm.rename` の引数。作業ツリーのファイルかフォルダの名前を変更します（移動先にすでにあれば失敗します）。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RenameArgs {
    path: String,
    /// 作業ツリーからの相対パス（今の名前）
    from: String,
    /// 作業ツリーからの相対パス（新しい名前）
    to: String,
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

pub fn specs() -> Vec<CommandSpec> {
    vec![spec::<CreateArgs>("scm.create", "ファイル・フォルダを作成"), spec::<RenameArgs>("scm.rename", "名前の変更")]
}

pub fn run(files: &dyn TreeFiles, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "scm.create" => {
            let a: CreateArgs = parse_args(args)?;
            files.create(&absolute(&a.path)?, inside(&a.file)?, a.folder).map_err(failed)?;
            Ok(Value::Null)
        }
        "scm.rename" => {
            let a: RenameArgs = parse_args(args)?;
            files.rename(&absolute(&a.path)?, inside(&a.from)?, inside(&a.to)?).map_err(failed)?;
            Ok(Value::Null)
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は asterism-scm のファイル操作ではありません"))),
    }
}

/// 作業ツリーの中の相対パスで、git の管理のフォルダ（`.git`）に触れないもの。
fn inside(s: &str) -> Result<&str, CommandError> {
    let s = relative(s)?;
    if s.split('/').any(|p| p.eq_ignore_ascii_case(".git")) {
        return Err(CommandError::new(ErrorCode::InvalidArgs, format!(".git の中は扱えません: {s:?}")));
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use serde_json::json;

    use super::*;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<String>>);

    impl TreeFiles for Recorder {
        fn create(&self, _: &Path, file: &str, folder: bool) -> Result<(), String> {
            self.0.lock().unwrap().push(format!("create {file} {folder}"));
            Ok(())
        }
        fn rename(&self, _: &Path, from: &str, to: &str) -> Result<(), String> {
            self.0.lock().unwrap().push(format!("rename {from} {to}"));
            Ok(())
        }
    }

    #[test]
    fn refuses_paths_that_leave_the_tree_or_touch_git() {
        let r = Recorder::default();
        for file in ["../x", "/etc/x", "a/../../x", "", ".git/hooks/pre-commit", "sub/.GIT"] {
            assert!(run(&r, "scm.create", json!({ "path": "/w", "file": file })).is_err(), "{file}");
            assert!(run(&r, "scm.rename", json!({ "path": "/w", "from": "a.ts", "to": file })).is_err(), "{file}");
            assert!(run(&r, "scm.rename", json!({ "path": "/w", "from": file, "to": "a.ts" })).is_err(), "{file}");
        }
        assert!(run(&r, "scm.create", json!({ "path": "w", "file": "a.ts" })).is_err());
        assert!(r.0.lock().unwrap().is_empty());

        run(&r, "scm.create", json!({ "path": "/w", "file": "src/new.ts" })).unwrap();
        run(&r, "scm.create", json!({ "path": "/w", "file": "docs", "folder": true })).unwrap();
        run(&r, "scm.rename", json!({ "path": "/w", "from": "a.ts", "to": "src/b.ts" })).unwrap();
        assert_eq!(*r.0.lock().unwrap(), ["create src/new.ts false", "create docs true", "rename a.ts src/b.ts"]);
    }
}
