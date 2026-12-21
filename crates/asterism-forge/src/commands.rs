//! PR と Issue のコマンド（`forge.*`）。フォルダは呼ぶ側が明示で渡す。

use std::path::{Path, PathBuf};

use asterism_kernel::{
    command::CommandSpec,
    error::{CommandError, ErrorCode},
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    forge::{Forge, NewPr},
    issue_ref::{IssueRef, RepoId, parse_issue_ref, parse_remote, parse_repo_name},
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DirArgs {
    /// リポジトリかワークツリーの絶対パス
    path: String,
}

/// `forge.prCreate` の引数。今のブランチから PR を作成します。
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
    /// ドラフトの PR にする
    #[serde(default)]
    draft: bool,
    /// 確認に出したブランチ。今のブランチと違えば断る（ターミナルで git switch したあと、確認と違うブランチから作らない）
    #[serde(default)]
    branch: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct IssuesArgs {
    path: String,
    /// 読む件数の上限
    #[serde(default = "limit")]
    limit: u32,
}

/// `forge.issue` の引数。URL か番号で Issue を 1 件読みます。番号だけのときは、プロジェクトの origin のリポジトリから読みます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct IssueArgs {
    /// プロジェクトのフォルダ（番号だけのときは、ここの git の origin のリポジトリから読みます）
    path: String,
    /// Issue の URL か番号（`123`・`#123`）
    #[serde(rename = "ref")]
    reference: String,
    /// プロジェクトの Issue のリポジトリ（設定 `project.issue_repo`。`owner/name` か `host/owner/name`）。省略すると git の origin を使います
    #[serde(default)]
    issue_repo: Option<String>,
}

/// 引数の無いコマンド。GitHub CLI（gh）があるかと、どのアカウントでログインしているかを返します。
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
        spec::<CreateArgs>("forge.prCreate", "PR を作成"),
        spec::<DirArgs>("forge.prStatus", "現在のブランチの PR"),
        spec::<IssuesArgs>("forge.issues", "開いている Issue"),
        spec::<IssueArgs>("forge.issue", "Issue を取得"),
        spec::<NoArgs>("forge.authStatus", "GitHub CLI のログイン状態"),
        spec::<DirArgs>("forge.checks", "現在のコミットの CI の結果"),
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
            let dir = absolute(&a.path)?;
            if let Some(want) = &a.branch {
                // ブランチに居なければ確かめない（gh が断る）
                if let Some(now) = forge.branch(&dir).map_err(failed)?.filter(|now| now != want) {
                    return Err(CommandError::new(
                        ErrorCode::Failed,
                        format!(
                            "今のブランチ（{now}）が表示（{want}）と異なります。最新の状態を確認してから、もう一度作成してください"
                        ),
                    ));
                }
            }
            let pr = NewPr { title: a.title.trim(), body: &a.body, base: a.base.as_deref(), draft: a.draft };
            Ok(json!(forge.create_pr(&dir, &pr).map_err(failed)?))
        }
        "forge.prStatus" => {
            let a: DirArgs = parse(args)?;
            Ok(json!(forge.pr_for_branch(&absolute(&a.path)?).map_err(failed)?))
        }
        "forge.issues" => {
            let a: IssuesArgs = parse(args)?;
            Ok(json!(forge.issues(&absolute(&a.path)?, a.limit.clamp(1, 200)).map_err(failed)?))
        }
        "forge.issue" => {
            let a: IssueArgs = parse(args)?;
            let dir = absolute(&a.path)?;
            let reference = parse_issue_ref(&a.reference).map_err(|m| CommandError::new(ErrorCode::InvalidArgs, m))?;
            // プロジェクトの Issue のリポジトリ（設定、無ければ origin）。番号だけのときはここから読み、URL のときは違うリポジトリかを知らせるのに使う
            let origin = forge.origin_url(&dir).map_err(failed)?.as_deref().and_then(parse_remote);
            let project = match a.issue_repo.as_deref().filter(|s| !s.trim().is_empty()) {
                Some(s) => Some(
                    parse_repo_name(s, origin.as_ref().map_or("github.com", |o| o.host.as_str())).ok_or_else(|| {
                        CommandError::new(
                            ErrorCode::InvalidArgs,
                            format!("Issue のリポジトリ {s:?} を読み取れません。owner/name の形で指定してください"),
                        )
                    })?,
                ),
                None => origin,
            };
            let (repo, number) = match reference {
                IssueRef::Url { repo, number } => (repo, number),
                IssueRef::Number(n) => (
                    project.clone().ok_or_else(|| {
                        failed("このプロジェクトの git の origin が GitHub のリポジトリではありません。Issue の URL を入力するか、プロジェクトの設定で Issue のリポジトリを指定してください")
                    })?,
                    n,
                ),
            };
            let issue = forge.issue(&repo.gh_arg(), number).map_err(failed)?;
            // 番号が Pull Request のものだったとき（GitHub では Issue と番号を共有する）。リポジトリ名が pull のこともあるので、番号の前の要素で見る
            if issue.url.trim_end_matches('/').rsplit('/').nth(1) == Some("pull") {
                return Err(CommandError::new(
                    ErrorCode::InvalidArgs,
                    format!("#{number} は PR です。Issue の URL か番号を入力してください"),
                ));
            }
            // 画面は repo と projectRepo の文字列の一致で「別のリポジトリの Issue」を見分けるので、ここで綴りを揃える
            // （GitHub は大文字小文字を区別しない。host が違えば同じ owner/name でも別のリポジトリなので host を付ける）
            let same_host = project.as_ref().is_none_or(|p| p.host.eq_ignore_ascii_case(&repo.host));
            let show = |r: &RepoId| if same_host { r.name.clone() } else { r.gh_arg() };
            let project_repo = project.as_ref().map(|p| {
                if same_host && p.name.eq_ignore_ascii_case(&repo.name) { repo.name.clone() } else { show(p) }
            });
            Ok(json!({
                "number": issue.number,
                "title": issue.title,
                "body": issue.body,
                "state": issue.state,
                "url": issue.url,
                "repo": show(&repo),
                "projectRepo": project_repo,
            }))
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
        Err(CommandError::new(ErrorCode::InvalidArgs, format!("絶対パスで指定してください: {s}")))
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
        fn issue(&self, repo: &str, number: u64) -> Result<crate::forge::IssueDetail, String> {
            self.calls.lock().unwrap().push(format!("issue {repo} {number}"));
            let kind = if number == 5 { "pull" } else { "issues" };
            Ok(crate::forge::IssueDetail {
                number,
                title: "Fix login".into(),
                body: "b".into(),
                state: "open".into(),
                url: format!("https://github.com/{}/{kind}/{number}", repo.trim_start_matches("github.com/")),
            })
        }
        fn origin_url(&self, _: &Path) -> Result<Option<String>, String> {
            Ok(Some("git@github.com:octo/app.git".into()))
        }
        fn branch(&self, _: &Path) -> Result<Option<String>, String> {
            Ok(Some("asterism/fix".into()))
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
        // ターミナルで別のブランチに移ったあとの、古い確認からの作成
        assert_eq!(bad(json!({ "path": "/w", "title": "t", "branch": "main" })), ErrorCode::Failed);
        run(&f, "forge.prCreate", json!({ "path": "/w", "title": "t", "branch": "asterism/fix" })).unwrap();
        assert_eq!(*f.calls.lock().unwrap(), ["create Fix \"b\" None false", "create t \"\" None false"]);
    }

    #[test]
    fn status_and_issues() {
        let f = FakeForge::default();
        assert_eq!(run(&f, "forge.prStatus", json!({ "path": "/w" })).unwrap(), Value::Null);
        run(&f, "forge.issues", json!({ "path": "/w", "limit": 9999 })).unwrap();
        assert_eq!(*f.calls.lock().unwrap(), ["issues 200"], "件数は 200 まで");
    }

    #[test]
    fn an_issue_by_number_is_read_from_origin_and_a_url_says_which_repository_it_is_from() {
        let f = FakeForge::default();
        let got = run(&f, "forge.issue", json!({ "path": "/w", "ref": "#12" })).unwrap();
        assert_eq!(
            (got["repo"].clone(), got["projectRepo"].clone(), got["title"].clone()),
            (json!("octo/app"), json!("octo/app"), json!("Fix login"))
        );
        let other =
            run(&f, "forge.issue", json!({ "path": "/w", "ref": "https://github.com/someone/else/issues/3" })).unwrap();
        assert_eq!((other["repo"].clone(), other["projectRepo"].clone()), (json!("someone/else"), json!("octo/app")));
        assert_eq!(f.calls.lock().unwrap()[..2], ["issue github.com/octo/app 12", "issue github.com/someone/else 3"]);
        // 設定の Issue のリポジトリがあれば、番号はそこから読み、そこを「プロジェクトのリポジトリ」として返す
        let set = run(&f, "forge.issue", json!({ "path": "/w", "ref": "9", "issueRepo": "octo/issues" })).unwrap();
        assert_eq!((set["repo"].clone(), set["projectRepo"].clone()), (json!("octo/issues"), json!("octo/issues")));
        assert_eq!(f.calls.lock().unwrap().last().unwrap(), "issue github.com/octo/issues 9");
        assert!(run(&f, "forge.issue", json!({ "path": "/w", "ref": "9", "issueRepo": "bad" })).is_err());
        let pr = run(&f, "forge.issue", json!({ "path": "/w", "ref": "5" })).unwrap_err();
        assert!(pr.message.contains("は PR です"), "{}", pr.message);
        assert_eq!(
            run(&f, "forge.issue", json!({ "path": "/w", "ref": "https://github.com/o/r/pull/1" })).unwrap_err().code,
            ErrorCode::InvalidArgs
        );
        // リポジトリ名が pull でも、Issue の URL は Issue として読む
        let named_pull =
            run(&f, "forge.issue", json!({ "path": "/w", "ref": "https://github.com/example/pull/issues/123" }))
                .unwrap();
        assert_eq!(named_pull["repo"], "example/pull");
    }

    #[test]
    fn the_same_repository_is_spelled_the_same_and_another_host_is_named() {
        let f = FakeForge::default();
        let upper =
            run(&f, "forge.issue", json!({ "path": "/w", "ref": "https://github.com/Octo/App/issues/3" })).unwrap();
        assert_eq!((upper["repo"].clone(), upper["projectRepo"].clone()), (json!("Octo/App"), json!("Octo/App")));
        let ghe = run(&f, "forge.issue", json!({ "path": "/w", "ref": "https://ghe.example.com/octo/app/issues/3" }))
            .unwrap();
        assert_eq!(
            (ghe["repo"].clone(), ghe["projectRepo"].clone()),
            (json!("ghe.example.com/octo/app"), json!("github.com/octo/app"))
        );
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
