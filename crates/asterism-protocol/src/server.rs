use std::{
    io::{self, BufReader},
    os::unix::{
        fs::{FileTypeExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::Arc,
    thread,
};

use crate::{
    frame_io::{parse_request, read_line, write_frame},
    message::{Frame, Request, Response},
};

/// 要求を受けて答えを返す処理（ADE が core につなぐ）。
pub type RequestHandler = Arc<dyn Fn(Request) -> Response + Send + Sync>;

/// 開いているソケット。落とすとソケットのファイルを消す。
#[derive(Debug)]
pub struct Server {
    path: PathBuf,
}

#[derive(Debug)]
pub enum ServeError {
    /// 同じソケットで、もう別の Asterism が受け付けている
    AlreadyRunning(PathBuf),
    Io(io::Error),
}

impl std::fmt::Display for ServeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyRunning(p) => write!(f, "別の Asterism がすでに {} で待ち受けています", p.display()),
            Self::Io(e) => write!(f, "ソケットを開けません: {e}"),
        }
    }
}

/// 次の要求を待つ時間の上限
const IDLE: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// ソケットを開き、接続ごとにスレッドを立てて要求を処理する。
/// すでにソケットがあるときは、つながれば別の起動とみなして開かない。つながらなければ古いものとして消す。ソケットでないファイルは消さずに誤りにする。
pub fn serve(path: &Path, handler: RequestHandler) -> Result<Server, ServeError> {
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        // ソケットでないもの（同じ名前の普通のファイルなど）は消さない
        if !meta.file_type().is_socket() {
            return Err(ServeError::Io(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} はソケットではありません", path.display()),
            )));
        }
        if UnixStream::connect(path).is_ok() {
            return Err(ServeError::AlreadyRunning(path.to_path_buf()));
        }
        std::fs::remove_file(path).map_err(ServeError::Io)?;
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(ServeError::Io)?;
    }
    let listener = UnixListener::bind(path).map_err(ServeError::Io)?;
    // 自分だけが読み書きできるようにする
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(ServeError::Io)?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let handler = handler.clone();
            thread::spawn(move || {
                let _ = serve_connection(stream, &*handler);
            });
        }
    });
    Ok(Server { path: path.to_path_buf() })
}

/// 1 つの接続で、閉じられるまで 1 行ずつ答える。読めない行にも誤りを返し、接続は切らない。
fn serve_connection(stream: UnixStream, handler: &(dyn Fn(Request) -> Response + Send + Sync)) -> io::Result<()> {
    // 次の要求を待つのは IDLE まで（何も送らない接続がスレッドを持ち続けないように）。
    // 要求の処理中（terminal.wait・agent.wait の長い待ち）は読んでいないので、この上限は掛からない
    stream.set_read_timeout(Some(IDLE))?;
    // 答えを書くのも IDLE まで（読まなくなった相手に書きかけのまま、スレッドが残らないように）
    stream.set_write_timeout(Some(IDLE))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;
    while let Some(line) = read_line(&mut reader)? {
        if line.trim().is_empty() {
            continue;
        }
        let frame = match parse_request(&line) {
            Ok((id, request)) => Frame::response(id, handler(request)),
            Err(error) => error,
        };
        write_frame(&mut writer, &frame)?;
    }
    Ok(())
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
