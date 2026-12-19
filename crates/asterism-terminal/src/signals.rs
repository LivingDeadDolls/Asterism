//! エージェントの TUI が端末に出す合図を、出力の流れから拾う（DESIGN §2「エージェントとの接続」の A: 端末の層）。
//! 拾うのは OSC 7501（Codex などの状態: `state=working|idle|blocked|clear`）、OSC 9 / OSC 777（デスクトップ通知の文）、
//! OSC 0 / 2（題名。Claude Code は先頭の印で作業中（回る印）か待ち（✳）かを示す）。出力は塊で届くので、途中で切れた OSC は次の塊とつなぐ。

/// 拾った合図。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signal {
    /// 作業中
    Working,
    /// 人の答えを待っている（承認など）。`kind` は OSC 7501 の `kind`（`permission` など）
    Blocked { kind: Option<String> },
    /// 入力待ち（ターンが終わった。OSC 7501 の idle・clear）
    Idle,
    /// 題名の待ちの印（Claude Code の `✳`）。入力待ちと確認待ちの両方で出るので、確認待ちは解かない
    TitleIdle,
    /// デスクトップ通知の文（OSC 9 / 777）
    Notice(String),
}

/// 途中で切れた OSC を持ち越す上限（これより長い OSC は捨てる）。
const MAX_OSC: usize = 4096;

/// 出力の流れを読み、合図を返す。端末ごとに 1 つ持つ。
#[derive(Default)]
pub struct SignalReader {
    /// `ESC ]` から終わりまでの途中（`ESC ]` は含まない）。None なら OSC の外
    osc: Option<Vec<u8>>,
    /// 直前の塊が ESC で終わった
    esc: bool,
    /// OSC 7501 の状態を読んだ（エージェントが承認待ちを知らせる手段を持つ。読んだ側が下ろす）
    pub saw_status: bool,
}

impl SignalReader {
    pub fn feed(&mut self, data: &[u8]) -> Vec<Signal> {
        let mut out = vec![];
        for &b in data {
            match self.osc.as_mut() {
                None => {
                    if self.esc && b == b']' {
                        self.osc = Some(vec![]);
                    }
                    self.esc = b == 0x1b;
                }
                Some(buf) => {
                    // 終わりは BEL か ST（ESC \）
                    if b == 0x07 || (self.esc && b == b'\\') {
                        if self.esc {
                            buf.pop();
                        }
                        let body = std::mem::take(buf);
                        self.osc = None;
                        self.esc = false;
                        let body = String::from_utf8_lossy(&body);
                        let signal = parse(&body);
                        self.saw_status |= signal.is_some() && body.starts_with("7501;");
                        out.extend(signal);
                        continue;
                    }
                    self.esc = b == 0x1b;
                    buf.push(b);
                    if buf.len() > MAX_OSC {
                        self.osc = None;
                    }
                }
            }
        }
        out
    }
}

fn parse(body: &str) -> Option<Signal> {
    let (code, rest) = body.split_once(';').unwrap_or((body, ""));
    match code {
        "7501" => state_of(rest),
        // iTerm2 の形（`9;文`）。ConEmu の `9;4;…`（進み具合）などの数字だけで始まるものは通知ではない
        "9" if !rest.is_empty() && !rest.split(';').next().is_some_and(|p| p.chars().all(|c| c.is_ascii_digit())) => {
            Some(Signal::Notice(rest.to_string()))
        }
        // rxvt の形（`777;notify;題;本文`）
        "777" => rest.strip_prefix("notify;").map(|r| Signal::Notice(r.replacen(';', ": ", 1))),
        "0" | "2" => title_state(rest),
        _ => None,
    }
}

/// `state=blocked:app=codex:kind=permission` の形。
fn state_of(rest: &str) -> Option<Signal> {
    let field = |key: &str| rest.split(':').find_map(|p| p.strip_prefix(key).and_then(|v| v.strip_prefix('=')));
    match field("state")? {
        "working" => Some(Signal::Working),
        "idle" | "clear" => Some(Signal::Idle),
        "blocked" => Some(Signal::Blocked { kind: field("kind").map(String::from) }),
        _ => None,
    }
}

/// Claude Code の題名の先頭の印: `✳` は待ち、点字の回る印や `◐◓◑◒` は作業中。それ以外の題名からは何も分からない。
fn title_state(title: &str) -> Option<Signal> {
    let first = title.chars().next()?;
    if first == '✳' {
        Some(Signal::TitleIdle)
    } else if ('\u{2800}'..='\u{28FF}').contains(&first) || "◐◓◑◒".contains(first) {
        Some(Signal::Working)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_states_and_notices_are_read_across_chunks() {
        let mut r = SignalReader::default();
        let all = b"\x1b]7501;state=working:app=codex\x1b\\x\x1b]7501;state=blocked:app=codex:kind=permission\x1b\\\x1b]9;Approval requested: ls\x07\x1b]7501;state=idle:app=codex\x1b\\";
        // 1 バイトずつ渡しても同じ
        let got: Vec<Signal> = all.iter().flat_map(|b| r.feed(&[*b])).collect();
        assert_eq!(
            got,
            [
                Signal::Working,
                Signal::Blocked { kind: Some("permission".into()) },
                Signal::Notice("Approval requested: ls".into()),
                Signal::Idle,
            ]
        );
    }

    #[test]
    fn claude_titles_and_other_oscs() {
        let mut r = SignalReader::default();
        let got = r.feed("\x1b]0;✳ README.md への追記\x07\x1b]0;◐ README.md への追記\x07\x1b]0;zsh\x07\x1b]8;;https://x\x07\x1b]7501;?\x07\x1b]9;4;1;50\x07\x1b]777;notify;Claude;done\x07".as_bytes());
        assert_eq!(got, [Signal::TitleIdle, Signal::Working, Signal::Notice("Claude: done".into())]);
    }

    #[test]
    fn a_runaway_osc_is_dropped() {
        let mut r = SignalReader::default();
        let mut long = b"\x1b]9;".to_vec();
        long.extend(std::iter::repeat_n(b'a', MAX_OSC + 10));
        long.extend(b"\x07\x1b]7501;state=idle\x07");
        assert_eq!(r.feed(&long), [Signal::Idle]);
    }
}
