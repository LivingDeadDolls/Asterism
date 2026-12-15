//! GitHub の adapter。`gh` コマンド（利用者の `gh auth login` の認証を使う）を呼んで、asterism-forge の port（`Forge`）を実装する。
//! Asterism はトークンを持たない（設定にもキーチェーンにも書かない）。

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use asterism_forge::forge::{Forge, Issue, NewPr, PrState, PullRequest};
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

    /// `dir` で gh を実行し、標準出力を返す。失敗したら標準エラー（無ければ終了の様子）を返す。
    /// 入力を待たない（標準入力を閉じ、gh の対話を切る）。
    fn run(&self, dir: &Path, args: &[&str]) -> Result<String, String> {
        if !dir.is_absolute() || !dir.is_dir() {
            return Err(format!("{} はフォルダではありません", dir.display()));
        }
        // gh は親フォルダへ遡ってリポジトリを探すので、git の作業ツリーの一番上（`.git` がある。ワークツリーではファイル）でなければ断る
        // （git でないプロジェクトから、外側の別のリポジトリの PR や Issue を読み書きしないように）
        if !dir.join(".git").exists() {
            return Err(format!("{} は git のリポジトリ（の一番上）ではありません", dir.display()));
        }
        let out = Command::new(&self.program)
            .args(args)
            .current_dir(dir)
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .env("NO_COLOR", "1")
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("gh を実行できません（GitHub CLI を入れて `gh auth login` してください）: {e}"))?;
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
        self.pr_for_branch(dir)?.ok_or_else(|| "PR を作りましたが、読み直せませんでした".into())
    }

    fn pr_for_branch(&self, dir: &Path) -> Result<Option<PullRequest>, String> {
        match self.run(dir, &["pr", "view", "--json", "number,url,state,isDraft"]) {
            Ok(out) => {
                let pr: GhPr = serde_json::from_str(&out).map_err(|e| format!("gh の出力を読めません: {e}"))?;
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
        let list: Vec<GhIssue> = serde_json::from_str(&out).map_err(|e| format!("gh の出力を読めません: {e}"))?;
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
}
