//! `git` コマンドの呼び出し。

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
};

/// `git` を呼ぶもの。`envs` はテストで利用者の git の設定から切り離すために使う。
#[derive(Debug, Clone, Default)]
pub struct GitCli {
    envs: Vec<(OsString, OsString)>,
}

impl GitCli {
    pub fn new() -> Self {
        Self::default()
    }

    /// 利用者の git の設定（署名・フック・既定のブランチ名など）を読まない git。テスト用。
    pub fn isolated() -> Self {
        let envs = [
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_AUTHOR_NAME", "test"),
            ("GIT_AUTHOR_EMAIL", "test@example.invalid"),
            ("GIT_COMMITTER_NAME", "test"),
            ("GIT_COMMITTER_EMAIL", "test@example.invalid"),
        ];
        Self { envs: envs.iter().map(|(k, v)| (k.into(), v.into())).collect() }
    }

    /// `dir` で git を実行し、標準出力（前後の空白を除く）を返す。失敗したら標準エラーを返す。
    pub fn run(&self, dir: &Path, args: &[&str]) -> Result<String, String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .output()
            .map_err(|e| format!("git を実行できません: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() { format!("git {} が失敗しました", args.join(" ")) } else { err })
        }
    }

    /// `dir` が git の作業ツリーの一番上か。違えば（git は親へ遡るので、別のリポジトリの中でも動いてしまう）エラー。
    pub fn check_top(&self, dir: &Path) -> Result<PathBuf, String> {
        let want = dir.canonicalize().map_err(|e| format!("{} を開けません: {e}", dir.display()))?;
        let top = self.run(dir, &["rev-parse", "--show-toplevel"]).ok().map(PathBuf::from);
        match top.and_then(|t| t.canonicalize().ok()) {
            Some(t) if t == want => Ok(want),
            _ => Err(format!("{} は git のリポジトリ（の一番上）ではありません", dir.display())),
        }
    }

    /// その ref がコミットを指していれば true。
    pub fn has_commit(&self, root: &Path, rev: &str) -> bool {
        self.run(root, &["rev-parse", "--verify", "-q", &format!("{rev}^{{commit}}")]).is_ok()
    }
}
