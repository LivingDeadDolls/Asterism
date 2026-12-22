use asterism_kernel::{command::CommandSpec, error::CommandError, event::Event};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 版番号。線に乗る型（kernel の CommandSpec・CommandError・Event を含む）の形を変えたら上げる。
pub const VERSION: u32 = 5;

/// ソケットを流れる 1 行。どちらの側からも要求とイベントを出せる形にしておく（DESIGN §3.7。プラグインは後で）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Frame {
    Request {
        v: u32,
        id: u64,
        request: Request,
    },
    Response {
        v: u32,
        id: u64,
        response: Response,
    },
    /// 今は送らない（購読は未実装）。封筒の形だけ決めておく
    Event {
        v: u32,
        event: Event,
    },
}

/// CLI（やプラグイン）から ADE への要求。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    /// つながるかと、版番号の確認
    Hello,
    /// core に登録されているコマンドの説明
    Commands,
    /// core のコマンドを実行する
    Run {
        command: String,
        #[serde(default)]
        args: Value,
    },
}

/// 要求への答え。コマンドの失敗（CommandFailed）と、protocol の誤り（ProtocolError）は分ける。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Response {
    Hello {
        app: String,
        protocol: u32,
    },
    Commands {
        commands: Vec<CommandSpec>,
    },
    Ok {
        value: Value,
    },
    CommandFailed {
        error: CommandError,
    },
    /// 版の不一致・知らない要求・壊れた JSON。接続は切らない
    ProtocolError {
        message: String,
    },
}

impl Frame {
    pub fn request(id: u64, request: Request) -> Self {
        Frame::Request { v: VERSION, id, request }
    }

    pub fn response(id: u64, response: Response) -> Self {
        Frame::Response { v: VERSION, id, response }
    }
}
