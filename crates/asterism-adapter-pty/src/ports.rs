//! 待ち受けている TCP のポート（`ps` で親子をたどり、`lsof` で LISTEN のソケットを調べる）。

use std::{collections::HashMap, process::Command};

use asterism_terminal::pty::Listening;

/// 親をたどる回数の上限（壊れた表で回り続けないように）
const MAX_DEPTH: usize = 64;

/// `roots` のプロセスとその子孫が待ち受けている TCP のポート。調べられなければ空。
pub fn listening(roots: &[u32]) -> Vec<Listening> {
    if roots.is_empty() {
        return vec![];
    }
    // GUI から起動すると PATH に /usr/sbin が無いことがあるので、置き場所で呼ぶ
    let (Some(ps), Some(lsof)) = (
        output("/bin/ps", &["-axo", "pid=,ppid="]),
        // 見つからないと 1 で終わる（出力は空）
        output("/usr/sbin/lsof", &["-nP", "-iTCP", "-sTCP:LISTEN", "-Fpcn"]),
    ) else {
        return vec![];
    };
    pick(roots, &parents(&ps), &sockets(&lsof))
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `ps -axo pid=,ppid=` を読む（pid → 親の pid）。
fn parents(ps: &str) -> HashMap<u32, u32> {
    ps.lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            Some((f.next()?.parse().ok()?, f.next()?.parse().ok()?))
        })
        .collect()
}

/// `lsof -F pcn` を読む（pid・コマンド名・ポート）。`n` は `*:5173`・`127.0.0.1:3000`・`[::1]:8080` の形。
fn sockets(lsof: &str) -> Vec<(u32, String, u16)> {
    let (mut pid, mut command) = (0, String::new());
    let mut out = vec![];
    for line in lsof.lines() {
        let (tag, value) = line.split_at(line.len().min(1));
        match tag {
            "p" => pid = value.parse().unwrap_or(0),
            "c" => command = value.to_string(),
            "n" => {
                if let Some(port) = value.rsplit(':').next().and_then(|p| p.parse().ok()) {
                    out.push((pid, command.clone(), port));
                }
            }
            _ => {}
        }
    }
    out
}

/// ソケットのうち、先祖（か自身）が `roots` にあるものだけ。
fn pick(roots: &[u32], parents: &HashMap<u32, u32>, sockets: &[(u32, String, u16)]) -> Vec<Listening> {
    sockets
        .iter()
        .filter_map(|(pid, command, port)| {
            let mut p = *pid;
            for _ in 0..MAX_DEPTH {
                if roots.contains(&p) {
                    return Some(Listening { port: *port, pid: *pid, command: command.clone(), root: p });
                }
                p = *parents.get(&p).filter(|&&up| up != p)?;
            }
            None
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sockets_under_the_roots_are_picked_with_the_root_they_descend_from() {
        // 100（シェル）→ 200（pnpm）→ 300（node）、101（別のシェル）、1（launchd）→ 400（ほかのアプリ）
        let ps = "  100     1\n  200   100\n  300   200\n  101     1\n  400     1\n    1     0\n";
        let lsof = "p300\ncnode\nf20\nn*:5173\nf21\nn[::1]:5173\np400\ncpostgres\nf5\nn127.0.0.1:5432\n";
        let got = pick(&[100, 101], &parents(ps), &sockets(lsof));
        let l = |port| Listening { port, pid: 300, command: "node".into(), root: 100 };
        assert_eq!(got, [l(5173), l(5173)]);
    }

    #[test]
    fn a_socket_line_without_a_port_is_skipped() {
        assert_eq!(sockets("p1\ncx\nnlocalhost\nn*:80\n"), [(1, "x".to_string(), 80)]);
    }
}
