use std::io::{self, BufRead, Read, Write};

use serde_json::Value;

use crate::message::{Frame, Response, VERSION};

/// 1 行 1 JSON で書く。
pub fn write_frame(w: &mut impl Write, frame: &Frame) -> io::Result<()> {
    let mut line = serde_json::to_string(frame).map_err(io::Error::other)?;
    line.push('\n');
    w.write_all(line.as_bytes())?;
    w.flush()
}

/// 1 行の上限（改行の来ない入力で、メモリを使い続けないように）
pub const MAX_LINE: usize = 32 * 1024 * 1024;

/// 1 行読む。接続が閉じたら None。上限を超えても改行が来なければエラー（接続を切る）
pub fn read_line(r: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut line = String::new();
    let n = r.take(MAX_LINE as u64).read_line(&mut line)?;
    if n == MAX_LINE && !line.ends_with('\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "1 行が長すぎます"));
    }
    Ok((n > 0).then_some(line))
}

/// 受け取った 1 行を要求として読む。読めないときは、相手に返す protocol の誤り（id が分かればその id で）を返す。
pub fn parse_request(line: &str) -> Result<(u64, crate::message::Request), Frame> {
    let raw: Value = serde_json::from_str(line).map_err(|e| {
        Frame::response(0, Response::ProtocolError { message: format!("JSON として読み取れません: {e}") })
    })?;
    let id = raw.get("id").and_then(Value::as_u64).unwrap_or(0);
    let err = |message: String| Frame::response(id, Response::ProtocolError { message });
    let v = raw.get("v").and_then(Value::as_u64);
    if v != Some(u64::from(VERSION)) {
        return Err(err(format!("protocol のバージョンが合いません（受け取ったのは {v:?}、こちらは {VERSION}）")));
    }
    match serde_json::from_value::<Frame>(raw) {
        Ok(Frame::Request { request, .. }) => Ok((id, request)),
        Ok(_) => Err(err("要求（kind = request）ではありません".into())),
        Err(e) => Err(err(format!("不明な要求か、形式が正しくありません: {e}"))),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_line_without_an_end_is_cut_at_the_limit() {
        let mut endless = std::io::BufReader::new(std::io::repeat(b'x'));
        assert_eq!(super::read_line(&mut endless).unwrap_err().kind(), std::io::ErrorKind::InvalidData);
    }
}
