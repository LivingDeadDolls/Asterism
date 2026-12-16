//! PR と Issue のコマンド（`forge.*`）。フォルダは呼ぶ側が明示で渡す。

use std::path::{Path, PathBuf};

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::forge::{Forge, NewPr};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DirArgs {
    /// リポジトリかワークツリーの絶対パス
    path: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateArgs {
    path: String,
    title: String,
    #[serde(default)]
    body: String,
    /// マージ先のブランチ（省略するとリポジトリの既定のブランチ）
    #[serde(default)]
    base: Option<String>,
    /// 下書きの PR にする
    #[serde(default)]
    draft: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct IssuesArgs {
    path: String,
    /// 読む件数の上限
    #[serde(default = "limit")]
    limit: u32,
}

/// 引数の無いコマンド。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NoArgs {}

fn limit() -> u32 {
    50
}

fn spec<A: JsonSchema>(id: &str, title: &str) -> CommandSpec {
    CommandSpec { id: id.into(), title: title.into(), args: schema_for!(A).to_value(), when: None, hidden: true }
}

/// この crate のコマンド（画面と CLI が使う。パレットには出さない）。
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec::<CreateArgs>("forge.prCreate", "今のブランチから PR を作る"),
        spec::<DirArgs>("forge.prStatus", "今のブランチの PR（無ければ null）"),
        spec::<IssuesArgs>("forge.issues", "開いている Issue"),
        spec::<NoArgs>("forge.authStatus", "GitHub CLI（gh）があるか・どのアカウントでログインしているか"),
        spec::<DirArgs>("forge.checks", "今のコミットの CI の結果（ワークフローごとに最後の実行）"),
    ]
}

pub fn run(forge: &dyn Forge, id: &str, args: Value) -> Result<Value, CommandError> {
    match id {
        "forge.prCreate" => {
            let a: CreateArgs = parse(args)?;
            if a.title.trim().is_empty() {
                return Err(CommandError::new(ErrorCode::InvalidArgs, "PR のタイトルが空です"));
            }
            if let Some(b) = a.base.as_deref().filter(|b| b.is_empty() || b.starts_with('-')) {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("マージ先のブランチにできません: {b:?}"),
                ));
            }
            let pr = NewPr { title: a.title.trim(), body: &a.body, base: a.base.as_deref(), draft: a.draft };
            Ok(json!(forge.create_pr(&absolute(&a.path)?, &pr).map_err(failed)?))
        }
        "forge.prStatus" => {
            let a: DirArgs = parse(args)?;
            Ok(json!(forge.pr_for_branch(&absolute(&a.path)?).map_err(failed)?))
        }
        "forge.issues" => {
            let a: IssuesArgs = parse(args)?;
            Ok(json!(forge.issues(&absolute(&a.path)?, a.limit.clamp(1, 200)).map_err(failed)?))
        }
        "forge.authStatus" => {
            let _: NoArgs = parse(args)?;
            Ok(json!(forge.auth_status().map_err(failed)?))
        }
        "forge.checks" => {
            let a: DirArgs = parse(args)?;
            Ok(json!(forge.checks(&absolute(&a.path)?).map_err(failed)?))
        }
        _ => Err(CommandError::new(ErrorCode::NotFound, format!("{id} は asterism-forge のコマンドではありません"))),
    }
}

fn parse<A: DeserializeOwned>(args: Value) -> Result<A, CommandError> {
    serde_json::from_value(args).map_err(|e| CommandError::new(ErrorCode::InvalidArgs, e.to_string()))
}

fn failed(message: impl Into<String>) -> CommandError {
    CommandError::new(ErrorCode::Failed, message)
}

fn absolute(s: &str) -> Result<PathBuf, CommandError> {
    let p = Path::new(s);
    if p.is_absolute() {
        Ok(p.to_path_buf())
    } else {
        Err(CommandError::new(ErrorCode::InvalidArgs, format!("{s} は絶対パスで書いてください")))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::forge::{Issue, PrState, PullRequest};

    #[derive(Default)]
    struct FakeForge {
        calls: Mutex<Vec<String>>,
    }

    impl Forge for FakeForge {
        fn create_pr(&self, _: &Path, pr: &NewPr) -> Result<PullRequest, String> {
            self.calls.lock().unwrap().push(format!("create {} {:?} {:?} {}", pr.title, pr.body, pr.base, pr.draft));
            Ok(PullRequest { number: 7, url: "https://example.invalid/pull/7".into(), state: PrState::Open })
        }
        fn pr_for_branch(&self, _: &Path) -> Result<Option<PullRequest>, String> {
            Ok(None)
        }
        fn issues(&self, _: &Path, limit: u32) -> Result<Vec<Issue>, String> {
            self.calls.lock().unwrap().push(format!("issues {limit}"));
            Ok(vec![Issue { number: 1, title: "t".into(), labels: vec![], author: "a".into() }])
        }
        fn checks(&self, _: &Path) -> Result<Vec<crate::forge::Check>, String> {
            self.calls.lock().unwrap().push("checks".into());
            Ok(vec![])
        }
        fn auth_status(&self) -> Result<crate::forge::AuthStatus, String> {
            Ok(crate::forge::AuthStatus { installed: true, ..Default::default() })
        }
    }

    #[test]
    fn create_checks_the_title_and_base_then_creates() {
        let f = FakeForge::default();
        let out = run(&f, "forge.prCreate", json!({ "path": "/w", "title": " Fix ", "body": "b" })).unwrap();
        assert_eq!(out, json!({ "number": 7, "url": "https://example.invalid/pull/7", "state": "open" }));
        let bad = |args: Value| run(&f, "forge.prCreate", args).unwrap_err().code;
        assert_eq!(bad(json!({ "path": "/w", "title": " " })), ErrorCode::InvalidArgs);
        assert_eq!(bad(json!({ "path": "/w", "title": "t", "base": "--repo=x" })), ErrorCode::InvalidArgs);
        assert_eq!(bad(json!({ "path": "rel", "title": "t" })), ErrorCode::InvalidArgs);
        assert_eq!(*f.calls.lock().unwrap(), ["create Fix \"b\" None false"]);
    }

    #[test]
    fn status_and_issues() {
        let f = FakeForge::default();
        assert_eq!(run(&f, "forge.prStatus", json!({ "path": "/w" })).unwrap(), Value::Null);
        run(&f, "forge.issues", json!({ "path": "/w", "limit": 9999 })).unwrap();
        assert_eq!(*f.calls.lock().unwrap(), ["issues 200"], "件数は 200 まで");
    }

    #[test]
    fn every_spec_is_runnable_and_namespaced() {
        let f = FakeForge::default();
        for s in specs() {
            assert!(s.id.starts_with("forge."));
            assert_eq!(run(&f, &s.id, json!({ "nope": 1 })).unwrap_err().code, ErrorCode::InvalidArgs, "{}", s.id);
        }
    }
}
