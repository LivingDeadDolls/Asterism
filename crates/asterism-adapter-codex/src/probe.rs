//! 使い捨ての CODEX_HOME で Codex の CLI を呼ぶ（版と、`app-server` の `hooks/list`）。

use std::{
    ffi::OsStr,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
    time::Duration,
};

use serde_json::Value;

/// 版を聞く・app-server を起動して答えるまでの上限（macOS の初回の検査や、SQLite の初期化で数秒かかる）
const TIMEOUT: Duration = Duration::from_secs(30);

/// 呼ぶ場所。`home` は CODEX_HOME、`cwd` は作業フォルダ（どちらも使い捨て）、`path` は codex（と npm で入れたときの node）を探す PATH
pub struct Scratch<'a> {
    pub home: &'a Path,
    pub cwd: &'a Path,
    pub path: Option<&'a OsStr>,
}

impl Scratch<'_> {
    fn codex(&self) -> Command {
        let mut cmd = Command::new("codex");
        cmd.env("CODEX_HOME", self.home).current_dir(self.cwd);
        if let Some(path) = self.path {
            cmd.env("PATH", path);
        }
        cmd
    }
}

/// `codex --version` の 1 行目（`codex-cli 0.178.0` など）。呼べなければ None
pub fn version(at: &Scratch) -> Option<String> {
    let mut cmd = at.codex();
    cmd.arg("--version");
    let line = first_line(cmd, "", |_| true)?;
    Some(line.trim().to_string()).filter(|v| !v.is_empty())
}

/// フックの定義（`-c` の値）を渡して app-server を起動し、`hooks/list` の答えの `result` を返す。
/// 答えられない（古い Codex・エラーの答え・時間切れ）なら None
pub fn hooks_list(at: &Scratch, hooks: &str) -> Option<Value> {
    let mut cmd = at.codex();
    // プラグインの起動は短い問い合わせには要らず、取ってきたものを残すので止める
    cmd.args(["-c", "features.plugins=false", "-c", hooks, "app-server"]);
    let cwd = serde_json::to_string(&at.cwd.to_string_lossy()).ok()?;
    let input = format!(
        "{}\n{}\n{{\"id\":2,\"method\":\"hooks/list\",\"params\":{{\"cwds\":[{cwd}]}}}}\n",
        r#"{"id":1,"method":"initialize","params":{"clientInfo":{"name":"asterism","title":"Asterism","version":"0.0.0"}}}"#,
        r#"{"method":"initialized"}"#,
    );
    // 間に知らせ（method だけの行）が挟まるので、id が 2 の行まで読み飛ばす
    let line = first_line(cmd, &input, |l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["id"] == 2))?;
    let answer: Value = serde_json::from_str(&line).ok()?;
    answer.get("result").cloned()
}

/// 起動して `input` を書き、`done` が真になる最初の行を返す。終わったら（時間切れでも）子は止める
fn first_line(mut cmd: Command, input: &str, done: impl Fn(&str) -> bool + Send + 'static) -> Option<String> {
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut stdin = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let found = BufReader::new(stdout).lines().map_while(Result::ok).find(|l| done(l));
        let _ = tx.send(found);
    });
    // app-server は標準入力が閉じると答える前に終わることがあるので、答えを受け取るまで開いておく
    let line = stdin.write_all(input.as_bytes()).ok().and_then(|()| rx.recv_timeout(TIMEOUT).ok().flatten());
    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();
    line
}
