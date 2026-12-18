//! git の出力を読む（`-z` の名前の一覧・`status --porcelain=v1 -z`・unified diff）。I/O なし。

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::git::{Change, ChangeKind, StatusEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum LineKind {
    Add,
    Del,
    Ctx,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DiffLine {
    #[serde(rename = "type")]
    pub kind: LineKind,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Hunk {
    pub header: String,
    pub lines: Vec<DiffLine>,
}

/// 1 ファイルの差分（画面の `FileDiff` と同じ形）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FileDiff {
    pub path: String,
    /// バイナリのファイル（行の差分は出さない）
    pub binary: bool,
    pub hunks: Vec<Hunk>,
}

fn fields(raw: &[u8]) -> Vec<String> {
    raw.split(|b| *b == 0).filter(|f| !f.is_empty()).map(|f| String::from_utf8_lossy(f).into_owned()).collect()
}

fn kind_of(c: char) -> ChangeKind {
    match c {
        'A' => ChangeKind::A,
        'D' => ChangeKind::D,
        'R' | 'C' => ChangeKind::R,
        '?' => ChangeKind::Untracked,
        // M・T（種類が変わった）・U（衝突）は「変わった」として見せる
        _ => ChangeKind::M,
    }
}

/// 全文検索で見つかった 1 行。
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Match {
    /// 作業ツリーからの相対パス
    pub path: String,
    /// 1 から数えた行
    pub line: u32,
    pub text: String,
}

/// `git grep -z -n` の出力（`パス\0行\0中身\n`）を読む。`limit` 件で打ち切り、打ち切ったかを返す。長い行は 300 文字で切る。
pub fn grep(raw: &[u8], limit: usize) -> (Vec<Match>, bool) {
    let raw = String::from_utf8_lossy(raw);
    let mut out = vec![];
    // 行ではなく区切りの順に読む（名前に改行があっても 1 件のまま。途中で切れた最後の 1 件は、行の番号まで読めたものだけ）
    let mut rest = raw.as_ref();
    while let Some((path, after)) = rest.split_once('\0') {
        let Some((line, after)) = after.split_once('\0') else { break };
        let (text, after) = after.split_once('\n').unwrap_or((after, ""));
        rest = after;
        let Ok(line) = line.parse() else { continue };
        if out.len() == limit {
            return (out, true);
        }
        out.push(Match { path: path.into(), line, text: text.chars().take(300).collect() });
    }
    (out, false)
}

/// `git diff --name-status -z -M` を読む。名前を変えたもの（`R100\0前\0後`）は後の名前で、前の名前を添える。
pub fn name_status(raw: &[u8]) -> Vec<Change> {
    let f = fields(raw);
    let mut out = vec![];
    let mut i = 0;
    while i < f.len() {
        let kind = kind_of(f[i].chars().next().unwrap_or('M'));
        if kind == ChangeKind::R && i + 2 < f.len() {
            out.push(Change { path: f[i + 2].clone(), kind, old_path: Some(f[i + 1].clone()) });
            i += 3;
        } else if i + 1 < f.len() {
            out.push(Change { path: f[i + 1].clone(), kind, old_path: None });
            i += 2;
        } else {
            break;
        }
    }
    out
}

/// 衝突しているファイル（merge・rebase などの途中）。`ours`・`theirs` はその側に版があるか（消した側は false）
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Conflict {
    pub path: String,
    pub ours: bool,
    pub theirs: bool,
}

/// `git status --porcelain=v1 -z` を読む。1 つのファイルがステージ済みと未ステージの両方に出ることがある。
/// 名前を変えたものは `XY 後\0前\0` の形（前の名前は old_path に残す）。衝突しているファイルは入れない（`conflicts`）
pub fn status(raw: &[u8]) -> Vec<StatusEntry> {
    read_status(raw).0
}

/// `git status --porcelain=v1 -z` のうち、衝突しているファイル（DD・AU・UD・UA・DU・AA・UU）
pub fn conflicts(raw: &[u8]) -> Vec<Conflict> {
    read_status(raw).1
}

fn read_status(raw: &[u8]) -> (Vec<StatusEntry>, Vec<Conflict>) {
    let (mut out, mut conflicts) = (vec![], vec![]);
    let mut parts = raw.split(|b| *b == 0).filter(|f| !f.is_empty());
    while let Some(entry) = parts.next() {
        let entry = String::from_utf8_lossy(entry);
        let mut chars = entry.chars();
        let (Some(x), Some(y)) = (chars.next(), chars.next()) else { continue };
        let path: String = entry.chars().skip(3).collect();
        // R・C は前の名前がもう 1 つ続く（読み飛ばす）。残すのは名前の変更（R）だけ: コピー（C）の元はそのまま残っているので、
        // ステージを外すときに一緒に外すと、コピー元の変更まで外れる
        // 未ステージの側（Y）の R・C も前の名前が続く（git add -N で移した先を足したときなど）
        let from = if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
            parts.next().map(|o| String::from_utf8_lossy(o).into_owned())
        } else {
            None
        };
        let old_path = from.clone().filter(|_| x == 'R');
        let unstaged_old = from.filter(|_| y == 'R');
        if x == '?' {
            out.push(StatusEntry { path, kind: ChangeKind::Untracked, staged: false, old_path: None });
            continue;
        }
        if matches!((x, y), ('D', 'D') | ('A', 'A') | ('U', _) | (_, 'U')) {
            // 版が無い側: こちらは DU・DD・UA（あちらだけが足した）、あちらは UD・DD・AU（こちらだけが足した）
            let ours = x != 'D' && (x, y) != ('U', 'A');
            let theirs = y != 'D' && (x, y) != ('A', 'U');
            conflicts.push(Conflict { path, ours, theirs });
            continue;
        }
        if x != ' ' {
            out.push(StatusEntry { path: path.clone(), kind: kind_of(x), staged: true, old_path });
        }
        if y != ' ' {
            out.push(StatusEntry { path, kind: kind_of(y), staged: false, old_path: unstaged_old });
        }
    }
    (out, conflicts)
}

/// unified diff（1 ファイル分）を読む。`@@` より前の見出しは飛ばす。
pub fn unified(path: &str, text: &str) -> FileDiff {
    let mut diff = FileDiff { path: path.into(), binary: false, hunks: vec![] };
    for line in text.lines() {
        if line.starts_with("Binary files ") || line == "GIT binary patch" {
            diff.binary = true;
            continue;
        }
        if line.starts_with("@@") {
            diff.hunks.push(Hunk { header: line.into(), lines: vec![] });
            continue;
        }
        let Some(hunk) = diff.hunks.last_mut() else { continue };
        let (kind, rest) = match line.chars().next() {
            Some('+') => (LineKind::Add, &line[1..]),
            Some('-') => (LineKind::Del, &line[1..]),
            Some(' ') => (LineKind::Ctx, &line[1..]),
            // `\ No newline at end of file` など
            _ => continue,
        };
        hunk.lines.push(DiffLine { kind, text: rest.into() });
    }
    diff
}

#[cfg(test)]
mod tests {
    #[test]
    fn grep_reads_path_line_and_text_and_stops_at_the_limit() {
        let raw = b"src/a.ts\x0012\x00const a = 1; // x\0y\nREADME.md\x003\x00# a\nbad\n";
        let (m, more) = super::grep(raw, 5);
        assert!(!more);
        assert_eq!(m.len(), 2);
        assert_eq!((m[0].path.as_str(), m[0].line, m[0].text.as_str()), ("src/a.ts", 12, "const a = 1; // x\0y"));
        assert_eq!(super::grep(raw, 1), (vec![m[0].clone()], true));
        let (m, _) = super::grep(b"a\nb.txt\x001\x00hit\nc.txt\x002\x00hit\n", 5);
        let got: Vec<(&str, u32)> = m.iter().map(|m| (m.path.as_str(), m.line)).collect();
        assert_eq!(got, [("a\nb.txt", 1), ("c.txt", 2)], "名前の改行で切らない");
    }

    use super::*;

    #[test]
    fn name_status_reads_renames_and_names_with_spaces_and_japanese() {
        let raw = b"M\0src/a b.ts\0R100\0old.txt\0new.txt\0D\0gone.rs\0A\0\xe6\x97\xa5\xe6\x9c\xac.md\0";
        let got = name_status(raw);
        assert_eq!(got.len(), 4);
        assert_eq!((got[0].path.as_str(), got[0].kind), ("src/a b.ts", ChangeKind::M));
        assert_eq!(
            (got[1].path.as_str(), got[1].kind, got[1].old_path.as_deref()),
            ("new.txt", ChangeKind::R, Some("old.txt"))
        );
        assert_eq!(got[2].kind, ChangeKind::D);
        assert_eq!(got[3].path, "日本.md");
        assert!(name_status(b"").is_empty());
    }

    #[test]
    fn status_splits_staged_and_unstaged_and_skips_rename_origins() {
        let raw = b"MM both.ts\0A  added.ts\0 D removed.ts\0R  new.ts\0old.ts\0C  copy.ts\0src.ts\0?? new file.txt\0";
        let got: Vec<(String, ChangeKind, bool)> =
            status(raw).into_iter().map(|s| (s.path, s.kind, s.staged)).collect();
        assert_eq!(
            got,
            [
                ("both.ts".into(), ChangeKind::M, true),
                ("both.ts".into(), ChangeKind::M, false),
                ("added.ts".into(), ChangeKind::A, true),
                ("removed.ts".into(), ChangeKind::D, false),
                ("new.ts".into(), ChangeKind::R, true),
                ("copy.ts".into(), ChangeKind::R, true),
                ("new file.txt".into(), ChangeKind::Untracked, false),
            ]
        );
        let olds: Vec<Option<String>> = status(raw).into_iter().filter(|s| s.staged).map(|s| s.old_path).collect();
        assert_eq!(
            olds[2..],
            [Some("old.ts".into()), None],
            "写した（C）ものは前の名前を残さない（外すときにコピー元まで外さない）"
        );
        // 未ステージの側の名前の変更（git add -N で移した先を足した）: 前の名前を読み飛ばし、未ステージの行に残す
        let moved = status(b" R dest.txt\0source.txt\0");
        assert_eq!(moved.len(), 1, "{moved:?}");
        assert_eq!(
            (moved[0].path.as_str(), moved[0].staged, moved[0].old_path.as_deref()),
            ("dest.txt", false, Some("source.txt"))
        );
        assert_eq!(status(raw)[4].old_path.as_deref(), Some("old.ts"), "名前を変えた前の名前を残す");
    }

    #[test]
    fn conflicts_are_kept_out_of_the_changes_with_the_sides_that_still_exist() {
        let raw = b"UU both.ts\0UD theirs-gone.ts\0DU ours-gone.ts\0AA added.ts\0DD gone.ts\0AU ours-only.ts\0UA theirs-only.ts\0M  ok.ts\0";
        assert_eq!(status(raw).len(), 1, "衝突はステージ済み・未ステージに出さない");
        let all = conflicts(raw);
        let got: Vec<(&str, bool, bool)> = all.iter().map(|c| (c.path.as_str(), c.ours, c.theirs)).collect();
        assert_eq!(
            got,
            [
                ("both.ts", true, true),
                ("theirs-gone.ts", true, false),
                ("ours-gone.ts", false, true),
                ("added.ts", true, true),
                ("gone.ts", false, false),
                ("ours-only.ts", true, false),
                ("theirs-only.ts", false, true)
            ]
        );
    }

    #[test]
    fn unified_reads_hunks_and_keeps_trailing_spaces() {
        let text = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n keep \n-old\n+new\n\\ No newline at end of file\n@@ -10 +10 @@ fn f\n-a\n+b\n";
        let d = unified("x", text);
        assert!(!d.binary);
        assert_eq!(d.hunks.len(), 2);
        assert_eq!(d.hunks[0].lines[0], DiffLine { kind: LineKind::Ctx, text: "keep ".into() });
        assert_eq!(d.hunks[0].lines.len(), 3, "No newline の行は入れない");
        assert_eq!(d.hunks[1].header, "@@ -10 +10 @@ fn f");
        let bin = unified("img.png", "diff --git a/img.png b/img.png\nBinary files /dev/null and b/img.png differ\n");
        assert!(bin.binary && bin.hunks.is_empty());
    }
}
