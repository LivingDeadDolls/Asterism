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

/// `git status --porcelain=v1 -z` を読む。1 つのファイルがステージ済みと未ステージの両方に出ることがある。
/// 名前を変えたものは `XY 後\0前\0` の形（前の名前は捨てる）。
pub fn status(raw: &[u8]) -> Vec<StatusEntry> {
    let mut out = vec![];
    let mut parts = raw.split(|b| *b == 0).filter(|f| !f.is_empty());
    while let Some(entry) = parts.next() {
        let entry = String::from_utf8_lossy(entry);
        let mut chars = entry.chars();
        let (Some(x), Some(y)) = (chars.next(), chars.next()) else { continue };
        let path: String = entry.chars().skip(3).collect();
        if x == 'R' || x == 'C' {
            parts.next();
        }
        if x == '?' {
            out.push(StatusEntry { path, kind: ChangeKind::Untracked, staged: false });
            continue;
        }
        if x != ' ' {
            out.push(StatusEntry { path: path.clone(), kind: kind_of(x), staged: true });
        }
        if y != ' ' {
            out.push(StatusEntry { path, kind: kind_of(y), staged: false });
        }
    }
    out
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
        let raw = b"MM both.ts\0A  added.ts\0 D removed.ts\0R  new.ts\0old.ts\0?? new file.txt\0";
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
                ("new file.txt".into(), ChangeKind::Untracked, false),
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
