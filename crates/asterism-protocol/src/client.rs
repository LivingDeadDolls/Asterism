use std::{
    io::{self, BufReader},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
};

use crate::{
    frame_io::{read_line, write_frame},
    message::{Frame, Request, Response, VERSION},
};

#[derive(Debug)]
pub enum CallError {
    /// ソケットがない・つながらない（アプリが起動していない）
    NotRunning(PathBuf),
    Io(io::Error),
    /// 答えが読めない・版が合わない
    Protocol(String),
}

impl std::fmt::Display for CallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotRunning(p) => write!(f, "Asterism が起動していません（ソケット: {}）", p.display()),
            Self::Io(e) => write!(f, "ソケットとのやり取りに失敗した: {e}"),
            Self::Protocol(m) => write!(f, "答えを読めない: {m}"),
        }
    }
}

/// 要求を 1 つ送り、答えを 1 つ受け取る。
pub fn call(path: &Path, request: Request) -> Result<Response, CallError> {
    let stream = UnixStream::connect(path).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => CallError::NotRunning(path.to_path_buf()),
        _ => CallError::Io(e),
    })?;
    let mut writer = stream.try_clone().map_err(CallError::Io)?;
    write_frame(&mut writer, &Frame::request(1, request)).map_err(CallError::Io)?;
    let line = read_line(&mut BufReader::new(stream))
        .map_err(CallError::Io)?
        .ok_or_else(|| CallError::Protocol("答えの前に接続が閉じた".into()))?;
    match serde_json::from_str::<Frame>(&line) {
        Ok(Frame::Response { v, response, .. }) if v == VERSION => Ok(response),
        Ok(Frame::Response { v, .. }) => {
            Err(CallError::Protocol(format!("protocol の版が合わない（アプリ {v}、CLI {VERSION}）")))
        }
        Ok(_) => Err(CallError::Protocol("答え（kind = response）ではない".into())),
        Err(e) => Err(CallError::Protocol(e.to_string())),
    }
}
