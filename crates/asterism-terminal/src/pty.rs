//! PTY の port。実装は asterism-adapter-pty（この crate は I/O を持たない）。

use std::{path::PathBuf, sync::Arc};

/// 起動するもの。
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnSpec {
    /// 作業フォルダ（タスクのワークツリーなど）
    pub cwd: PathBuf,
    pub program: String,
    pub args: Vec<String>,
    /// 足す環境変数（`LANG`・`TERM` が無いときの既定は adapter が入れる）
    pub env: Vec<(String, String)>,
    pub cols: u16,
    pub rows: u16,
}

/// 出力を受け取る（adapter の読み取りのスレッドから、読んだバイトの塊のまま呼ばれる）。
pub type OutputFn = Arc<dyn Fn(&[u8]) + Send + Sync>;
/// 子が終わったら呼ばれる。
pub type ExitFn = Arc<dyn Fn() + Send + Sync>;
/// 端末が行の入力を外したか（true なら長い行も欠けずに書ける）
pub type ReadyFn = Arc<dyn Fn() -> bool + Send + Sync>;
/// 入力を書く口（ターミナルの一覧のロックの外で呼べるもの）
pub type InputFn = Arc<dyn Fn(&[u8]) -> Result<(), String> + Send + Sync>;

/// 待ち受けている TCP のポート 1 つ（`Pty::listening`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listening {
    pub port: u16,
    /// 待ち受けているプロセス
    pub pid: u32,
    pub command: String,
    /// 渡した `roots` のうち、このプロセスの先祖（か自身）であるもの
    pub root: u32,
}

/// 動いている PTY 1 つ。
pub trait PtyProcess: Send {
    fn pid(&self) -> Option<u32>;
    fn write(&mut self, data: &[u8]) -> Result<(), String>;
    /// 入力を書く口。あれば、ターミナルの一覧のロックを放してから書く（読まないプロセスに大量に貼って書き込みが詰まっても、
    /// ほかのターミナルの操作と閉じる操作を止めない）。無ければ `write` をロックの中で呼ぶ
    fn input(&self) -> Option<InputFn> {
        None
    }
    /// 端末が行の入力（ICANON）を外したか（シェルの行エディタが入力を待ち始めた）を調べる口。分からなければ None
    fn line_editor_ready(&self) -> Option<ReadyFn> {
        None
    }
    fn resize(&mut self, cols: u16, rows: u16) -> Result<(), String>;
    /// 前面で動いているコマンドの名前。シェル自身が前面（何も動いていない）なら None
    fn foreground(&self) -> Option<String>;
    /// 前面のプロセスグループの番号。シェル自身が前面のとき・分からないときは None
    fn foreground_group(&self) -> Option<u32> {
        None
    }
    /// 今の画面に見えている文字（行ごとに改行で区切る）。読めなければ None
    fn screen(&self) -> Option<String> {
        None
    }
    /// プロセスグループに SIGHUP を送る（回収は adapter が別のスレッドで行い、終わったら ExitFn を呼ぶ）
    fn hangup(&mut self);
}

pub trait Pty: Send + Sync {
    fn spawn(&self, spec: &SpawnSpec, on_output: OutputFn, on_exit: ExitFn) -> Result<Box<dyn PtyProcess>, String>;
    /// 名前のうち、ターミナル（ログインシェル）から起動できるコマンド（PATH にあるもの）。既定は「分からない」で空
    fn which(&self, _names: &[String]) -> Vec<String> {
        Vec::new()
    }
    /// `roots` のプロセスとその子孫が待ち受けている TCP のポート。既定は「分からない」で空
    fn listening(&self, _roots: &[u32]) -> Vec<Listening> {
        Vec::new()
    }
}
