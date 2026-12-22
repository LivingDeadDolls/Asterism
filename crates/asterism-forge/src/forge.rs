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
}
