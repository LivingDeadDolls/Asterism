//! サービスを呼ぶ口（port）と、やり取りする型。

use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// PR の状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum PrState {
    Open,
    Draft,
    Merged,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PullRequest {
    pub number: u64,
    pub url: String,
    pub state: PrState,
}

/// 開いている Issue（画面の `Issue` と同じ形）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub labels: Vec<String>,
    pub author: String,
}

/// 1 件の Issue の中身（タスクに取り込む）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct IssueDetail {
    pub number: u64,
    pub title: String,
    pub body: String,
    /// `open` か `closed`
    pub state: String,
    pub url: String,
}

/// CI の結果（GitHub Actions のワークフローの、今のコミットの最後の実行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum CheckState {
    /// 待っている・実行中
    Pending,
    Success,
    /// 失敗・取り消し・時間切れ
    Failure,
    /// 飛ばした・結果なし
    Neutral,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Check {
    /// ワークフローの名前
    pub name: String,
    pub state: CheckState,
    pub url: String,
}

/// GitHub の `status`（queued・in_progress・completed など）と `conclusion`（success・failure など）から
pub fn check_state(status: &str, conclusion: &str) -> CheckState {
    match (status, conclusion) {
        ("completed", "success") => CheckState::Success,
        ("completed", "failure" | "timed_out" | "cancelled" | "action_required" | "startup_failure") => {
            CheckState::Failure
        }
        ("completed", _) => CheckState::Neutral,
        _ => CheckState::Pending,
    }
}

/// GitHub CLI（gh）の様子（設定の「GitHub」に出す）。トークンは読まない・持たない。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    /// gh が見つかったか
    pub installed: bool,
    /// 見つけた gh の場所
    pub path: Option<String>,
    /// `gh --version` の 1 行目
    pub version: Option<String>,
    /// ログインしているアカウント（ホストごと。無ければ空）
    pub accounts: Vec<Account>,
}

/// gh でログインしているアカウント 1 つ（`gh auth status --json hosts` の 1 件）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub host: String,
    pub login: String,
    /// そのホストで使っているアカウントか
    pub active: bool,
    /// `success` か、失敗の様子（`error`・`timeout` など）
    pub state: String,
    /// 権限（`repo, read:org, workflow` のような並び）
    #[serde(default)]
    pub scopes: String,
    /// git で使う方式（`https`・`ssh`）
    #[serde(default)]
    pub git_protocol: String,
    /// トークンの置き場所（`keyring`・`GH_TOKEN` など）
    #[serde(default)]
    pub token_source: String,
}

/// PR を作るときの中身。
#[derive(Debug, Clone, PartialEq)]
pub struct NewPr<'a> {
    pub title: &'a str,
    pub body: &'a str,
    /// マージ先のブランチ（None ならリポジトリの既定のブランチ）
    pub base: Option<&'a str>,
    pub draft: bool,
}

/// サービスを呼ぶ口。`dir` はリポジトリ（かそのワークツリー）のフォルダ。どれもネットワークを使い、時間がかかりうる。
pub trait Forge: Send + Sync {
    /// 今のブランチから PR を作る（ブランチは先に push してあること）
    fn create_pr(&self, dir: &Path, pr: &NewPr) -> Result<PullRequest, String>;
    /// 今のブランチの PR（無ければ None）
    fn pr_for_branch(&self, dir: &Path) -> Result<Option<PullRequest>, String>;
    /// 開いている Issue
    fn issues(&self, dir: &Path, limit: u32) -> Result<Vec<Issue>, String>;
    /// 今のコミットの CI（ワークフローごとに最後の実行。push していなければ空）
    fn checks(&self, dir: &Path) -> Result<Vec<Check>, String>;
    /// Issue を 1 件読む（`repo` は gh の `--repo` の形 `HOST/OWNER/REPO`）。見つからない・見る権限が無いときは理由を返す
    fn issue(&self, repo: &str, number: u64) -> Result<IssueDetail, String>;
    /// git の origin の URL（origin が無ければ None）
    fn origin_url(&self, dir: &Path) -> Result<Option<String>, String>;
    /// 今のブランチ名（ブランチに居なければ None。scm の画面に出す名前と同じ `git symbolic-ref --short`）
    fn branch(&self, dir: &Path) -> Result<Option<String>, String>;
    /// gh があるか・どのアカウントでログインしているか（リポジトリによらない）
    fn auth_status(&self) -> Result<AuthStatus, String>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_states() {
        assert_eq!(check_state("completed", "success"), CheckState::Success);
        assert_eq!(check_state("completed", "cancelled"), CheckState::Failure);
        assert_eq!(check_state("completed", "skipped"), CheckState::Neutral);
        assert_eq!(check_state("in_progress", ""), CheckState::Pending);
        assert_eq!(check_state("queued", ""), CheckState::Pending);
    }
}
