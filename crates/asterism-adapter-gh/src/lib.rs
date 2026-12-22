//! GitHub の adapter。`gh` コマンド（利用者の `gh auth login` の認証を使う）を呼んで、asterism-forge の port（`Forge`）を実装する。
//! Asterism はトークンを持たない（設定にもキーチェーンにも書かない）。

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use asterism_forge::forge::{
    Account, AuthStatus, Check, Forge, Issue, IssueDetail, NewPr, PrState, PullRequest, check_state,
};
use serde::Deserialize;

/// `gh` を呼ぶもの。`program` と `envs` はテストで偽の gh に差し替えるために使う。
#[derive(Debug, Clone)]
pub struct GhCli {
    program: PathBuf,
    envs: Vec<(OsString, OsString)>,
}

impl Default for GhCli {
    fn default() -> Self {
        Self { program: "gh".into(), envs: vec![] }
    }
}

impl GhCli {
    pub fn new() -> Self {
        Self::default()
    }

    /// 別の gh（テストの偽物）を呼ぶ。
    pub fn with_program(program: impl Into<PathBuf>, envs: Vec<(OsString, OsString)>) -> Self {
        Self { program: program.into(), envs }
    }

    /// gh の場所。名前だけなら PATH を探し、無ければ Homebrew などがよく置く場所を見る
    /// （Finder から起動した .app の PATH には /opt/homebrew/bin が無いため）。見つからなければ None
    fn locate(&self) -> Option<PathBuf> {
        if self.program.components().count() > 1 {
            return self.program.is_file().then(|| self.program.clone());
        }
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path)
            .chain(FALLBACK_DIRS.iter().map(PathBuf::from))
            .map(|d| d.join(&self.program))
            .find(|p| p.is_file())
    }

    /// `dir` で gh を実行し、標準出力を返す。失敗したら標準エラー（無ければ終了の様子）を返す。
    /// 入力を待たない（標準入力を閉じ、gh の対話を切る）。
    fn run(&self, dir: &Path, args: &[&str]) -> Result<String, String> {
        if !repo_root(dir)? {
            return Err(format!("{} は git のリポジトリのルートではありません", dir.display()));
        }
        self.exec(Some(dir), args)
    }

    fn exec(&self, dir: Option<&Path>, args: &[&str]) -> Result<String, String> {
        let program = self.locate().ok_or(
            "gh が見つかりません。GitHub CLI をインストールして `gh auth login` を実行してください（設定の「GitHub」から行えます）",
        )?;
        let mut cmd = Command::new(program);
        if let Some(dir) = dir {
            cmd.current_dir(dir);
        }
        let out = cmd
            .args(args)
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .env("NO_COLOR", "1")
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| {
                format!("gh を実行できません。GitHub CLI をインストールして `gh auth login` を実行してください（設定の「GitHub」から行えます）: {e}")
            })?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("gh {} が失敗しました（{}）", args.join(" "), out.status)
            } else {
                err
            })
        }
    }
}

/// `dir` が git の作業ツリーの一番上（`.git` がある。ワークツリーではファイル）か。フォルダでなければ誤り。
/// gh も git も親フォルダへ遡ってリポジトリを探すので、git でないプロジェクトから外側の別のリポジトリを読み書きしないように見る
fn repo_root(dir: &Path) -> Result<bool, String> {
    if !dir.is_absolute() || !dir.is_dir() {
        return Err(format!("{} はフォルダではありません", dir.display()));
    }
    Ok(dir.join(".git").exists())
}

/// PATH に無いときに gh を探す場所（Homebrew の Apple シリコン・Intel・Linux）
const FALLBACK_DIRS: [&str; 3] = ["/opt/homebrew/bin", "/usr/local/bin", "/home/linuxbrew/.linuxbrew/bin"];

/// `gh auth status --json hosts` の形（ホスト → アカウントの並び）。
#[derive(Deserialize)]
struct GhAuth {
    hosts: std::collections::BTreeMap<String, Vec<Account>>,
}

/// `gh pr view --json number,url,state,isDraft` の形。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhPr {
    number: u64,
    url: String,
    state: String,
    #[serde(default)]
    is_draft: bool,
}

impl From<GhPr> for PullRequest {
    fn from(p: GhPr) -> Self {
        let state = match p.state.as_str() {
            "MERGED" => PrState::Merged,
            "CLOSED" => PrState::Closed,
            _ if p.is_draft => PrState::Draft,
            _ => PrState::Open,
        };
        PullRequest { number: p.number, url: p.url, state }
    }
}

#[derive(Deserialize)]
struct GhLabel {
    name: String,
}

#[derive(Deserialize)]
struct GhAuthor {
    login: String,
}

/// `gh issue list --json number,title,labels,author` の形。
#[derive(Deserialize)]
struct GhIssue {
    number: u64,
    title: String,
    #[serde(default)]
    labels: Vec<GhLabel>,
    author: Option<GhAuthor>,
}

impl Forge for GhCli {
    fn create_pr(&self, dir: &Path, pr: &NewPr) -> Result<PullRequest, String> {
        let mut args = vec!["pr", "create", "--title", pr.title, "--body", pr.body];
        if let Some(base) = pr.base {
            args.extend(["--base", base]);
        }
        if pr.draft {
            args.push("--draft");
        }
        self.run(dir, &args)?;
        // 作った PR を読み直して、番号と状態を返す（create の出力は URL だけ）
        self.pr_for_branch(dir)?.ok_or_else(|| "PR を作成しましたが、内容を取得できませんでした".into())
    }

    fn pr_for_branch(&self, dir: &Path) -> Result<Option<PullRequest>, String> {
        match self.run(dir, &["pr", "view", "--json", "number,url,state,isDraft"]) {
            Ok(out) => {
                let pr: GhPr = serde_json::from_str(&out).map_err(|e| format!("gh の出力を読み取れません: {e}"))?;
                Ok(Some(pr.into()))
            }
            Err(e) if e.contains("no pull requests found") => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn issues(&self, dir: &Path, limit: u32) -> Result<Vec<Issue>, String> {
        let limit = limit.to_string();
        let out = self.run(
            dir,
            &["issue", "list", "--state", "open", "--limit", &limit, "--json", "number,title,labels,author"],
        )?;
        let list: Vec<GhIssue> = serde_json::from_str(&out).map_err(|e| format!("gh の出力を読み取れません: {e}"))?;
        Ok(list
            .into_iter()
            .map(|i| Issue {
                number: i.number,
                title: i.title,
                labels: i.labels.into_iter().map(|l| l.name).collect(),
                author: i.author.map(|a| a.login).unwrap_or_default(),
            })
            .collect())
    }

    fn issue(&self, repo: &str, number: u64) -> Result<IssueDetail, String> {
        let number = number.to_string();
        let out =
            self.exec(None, &["issue", "view", &number, "--repo", repo, "--json", "number,title,body,state,url"])?;
        let mut issue: IssueDetail =
            serde_json::from_str(&out).map_err(|e| format!("gh の出力を読み取れません: {e}"))?;
        // gh は OPEN・CLOSED で返す
        issue.state = issue.state.to_lowercase();
        Ok(issue)
    }

    fn origin_url(&self, dir: &Path) -> Result<Option<String>, String> {
        if !repo_root(dir)? {
            return Ok(None);
        }
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["remote", "get-url", "origin"])
            .output()
            .map_err(|e| e.to_string())?;
        let url = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok((out.status.success() && !url.is_empty()).then_some(url))
    }

    fn branch(&self, dir: &Path) -> Result<Option<String>, String> {
        if !repo_root(dir)? {
            return Err(format!("{} は git のリポジトリのルートではありません", dir.display()));
        }
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["symbolic-ref", "--short", "-q", "HEAD"])
            .output()
            .map_err(|e| e.to_string())?;
        let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok((out.status.success() && !name.is_empty()).then_some(name))
    }

    fn auth_status(&self) -> Result<AuthStatus, String> {
        let Some(path) = self.locate() else { return Ok(AuthStatus::default()) };
        let version = self.exec(None, &["--version"])?.lines().next().map(str::to_string);
        // --json のときは、ログインしていなくても 0 で終わる（失敗はアカウントの state に出る）
        // --json は 2025 年 9 月より前の gh には無い（そのときは unknown flag で失敗する）。更新すれば直ると分かる文にする
        let out = self.exec(None, &["auth", "status", "--json", "hosts"]).map_err(|e| {
            let v = version.as_deref().unwrap_or("gh");
            format!("{v} ではログイン状態を取得できません。gh をアップデートしてください（gh auth status --json に対応したバージョンが必要です）: {e}")
        })?;
        let auth: GhAuth = serde_json::from_str(&out).map_err(|e| format!("gh の出力を読み取れません: {e}"))?;
        Ok(AuthStatus {
            installed: true,
            path: Some(path.display().to_string()),
            version,
            accounts: auth.hosts.into_values().flatten().collect(),
        })
    }

    fn checks(&self, dir: &Path) -> Result<Vec<Check>, String> {
        // 今のコミット（ワークツリーの HEAD）の実行だけを見る
        // コミットの無いリポジトリでは、rev-parse HEAD は失敗しつつ標準出力に HEAD と出すので、--verify で何も出させない
        let head = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["rev-parse", "--verify", "-q", "HEAD"])
            .output()
            .map_err(|e| e.to_string())?;
        let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
        if head.is_empty() {
            return Ok(vec![]);
        }
        let out = self.run(
            dir,
            &["run", "list", "--commit", &head, "--limit", "50", "--json", "workflowName,status,conclusion,url"],
        )?;
        let runs: Vec<GhRun> = serde_json::from_str(&out).map_err(|e| format!("gh の出力を読み取れません: {e}"))?;
        Ok(latest_per_workflow(runs))
    }
}

/// `gh run list --json workflowName,status,conclusion,url` の形。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhRun {
    workflow_name: String,
    status: String,
    #[serde(default)]
    conclusion: String,
    url: String,
}

/// 新しい順に並んだ実行から、ワークフローごとに最初（最後の実行）だけを残す
fn latest_per_workflow(runs: Vec<GhRun>) -> Vec<Check> {
    let mut seen = std::collections::BTreeSet::new();
    runs.into_iter()
        .filter(|r| seen.insert(r.workflow_name.clone()))
        .map(|r| Check { state: check_state(&r.status, &r.conclusion), name: r.workflow_name, url: r.url })
        .collect()
}

#[cfg(test)]
mod check_tests {
    use asterism_forge::forge::CheckState;

    use super::*;

    #[test]
    fn keeps_the_latest_run_per_workflow() {
        let runs: Vec<GhRun> = serde_json::from_str(
            r#"[{"workflowName":"ci","status":"in_progress","conclusion":"","url":"u1"},
                {"workflowName":"ci","status":"completed","conclusion":"failure","url":"u0"},
                {"workflowName":"lint","status":"completed","conclusion":"success","url":"u2"}]"#,
        )
        .unwrap();
        let got: Vec<(String, CheckState)> = latest_per_workflow(runs).into_iter().map(|c| (c.name, c.state)).collect();
        assert_eq!(got, [("ci".to_string(), CheckState::Pending), ("lint".to_string(), CheckState::Success)]);
    }
}
