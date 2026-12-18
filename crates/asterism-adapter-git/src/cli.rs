//! `git` コマンドの呼び出し。

use std::{
    ffi::OsString,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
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
        self.run_bytes(dir, args, &[0]).map(|out| String::from_utf8_lossy(&out).trim().to_string())
    }

    /// `dir` で git を実行し、標準出力をそのまま返す（差分の行末の空白や `-z` の区切りを残す）。
    /// `ok` の終了コードを成功とみなす（`git diff --no-index` は差があると 1 で終わる）。
    /// 標準入力は閉じ、認証の入力を待たせない（push が固まらずに失敗するように）。
    pub fn run_bytes(&self, dir: &Path, args: &[&str], ok: &[i32]) -> Result<Vec<u8>, String> {
        let out = self.command(dir, args).output().map_err(|e| format!("git を実行できません: {e}"))?;
        finish(args, ok, out.status, out.stdout, &out.stderr)
    }

    /// `run_bytes` と同じだが、標準出力は `max` バイトまでしか読まない。超えたら git を止め、読んだ分と true を返す
    /// （検索で大きなファイルに当たっても、全部をメモリに読まないように）。
    // shortcut: 標準エラーは標準出力を読み終えてから読むので、git が標準エラーにパイプの容量（64KB 前後）を超えて書くと固まる。
    // 長い警告を出す git の使い方をここに通すようになったら、標準エラーを別のスレッドで読む
    pub fn run_capped(&self, dir: &Path, args: &[&str], ok: &[i32], max: usize) -> Result<(Vec<u8>, bool), String> {
        let mut child = self
            .command(dir, args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("git を実行できません: {e}"))?;
        let mut out = Vec::new();
        if let Some(stdout) = child.stdout.take() {
            stdout.take(max as u64 + 1).read_to_end(&mut out).map_err(|e| e.to_string())?;
        }
        if out.len() > max {
            let _ = child.kill();
            let _ = child.wait();
            out.truncate(max);
            return Ok((out, true));
        }
        let done = child.wait_with_output().map_err(|e| e.to_string())?;
        finish(args, ok, done.status, out, &done.stderr).map(|out| (out, false))
    }

    fn command(&self, dir: &Path, args: &[&str]) -> Command {
        let mut cmd = Command::new("git");
        cmd.arg("-C")
            .arg(dir)
            .args(args)
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .env("GIT_TERMINAL_PROMPT", "0")
            // エディタは開けない（標準入力が無い）。merge・rebase の --continue はメッセージを既定のまま使う
            .env("GIT_EDITOR", "true")
            .stdin(Stdio::null());
        cmd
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

/// `ok` の終了コードなら標準出力を、違えば標準エラー（無ければ何が失敗したか）を返す。
fn finish(args: &[&str], ok: &[i32], status: ExitStatus, stdout: Vec<u8>, stderr: &[u8]) -> Result<Vec<u8>, String> {
    if status.code().is_some_and(|c| ok.contains(&c)) {
        Ok(stdout)
    } else {
        let err = String::from_utf8_lossy(stderr).trim().to_string();
        Err(if err.is_empty() { format!("git {} が失敗しました", args.join(" ")) } else { err })
    }
}
