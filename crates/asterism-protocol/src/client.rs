use std::{
    io::{self, BufRead, BufReader},
    os::unix::{fs::FileTypeExt, net::UnixStream},
    path::{Path, PathBuf},
};

use crate::{
    frame_io::write_frame,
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
            Self::Io(e) => write!(f, "ソケットとの通信に失敗しました: {e}"),
            Self::Protocol(m) => write!(f, "応答を読み取れません: {m}"),
        }
    }
}

/// 要求を 1 つ送り、答えを 1 つ受け取る。
pub fn call(path: &Path, request: Request) -> Result<Response, CallError> {
    // ソケットでないもの（同じ名前の普通のファイル）も、アプリが受け付けていないのと同じ（connect の誤りは OS で違う）
    if std::fs::metadata(path).is_ok_and(|m| !m.file_type().is_socket()) {
        return Err(CallError::NotRunning(path.to_path_buf()));
    }
    let stream = UnixStream::connect(path).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => CallError::NotRunning(path.to_path_buf()),
        _ => CallError::Io(e),
    })?;
    let mut writer = stream.try_clone().map_err(CallError::Io)?;
    write_frame(&mut writer, &Frame::request(1, request)).map_err(CallError::Io)?;
    // 答えはアプリから来るので、要求の 1 行の上限（MAX_LINE）は掛けない（大きな結果も読めるように）
    let mut line = String::new();
    if BufReader::new(stream).read_line(&mut line).map_err(CallError::Io)? == 0 {
        return Err(CallError::Protocol("応答の前に接続が切れました".into()));
    }
    match serde_json::from_str::<Frame>(&line) {
        Ok(Frame::Response { v, response, .. }) if v == VERSION => Ok(response),
        Ok(Frame::Response { v, .. }) => {
            Err(CallError::Protocol(format!("protocol のバージョンが合いません（アプリ {v}、CLI {VERSION}）")))
        }
        Ok(_) => Err(CallError::Protocol("応答（kind = response）ではありません".into())),
        Err(e) => Err(CallError::Protocol(e.to_string())),
    }
}
