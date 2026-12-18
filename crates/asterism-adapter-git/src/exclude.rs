//! リポジトリの `info/exclude`（手元だけの無視の一覧。本体と全ワークツリーで 1 つ）のうち、Asterism が足す部分の書き換え（K65）。
//! ワークツリーごとに、始まりと終わりの印で囲んだ区画にする。ワークツリーを消すときはその区画だけを消す
//! （ほかのワークツリーの区画と、利用者が書いた行は残す。同じ行がほかの区画にもあれば、そちらで無視が続く）。

const START: &str = "# Asterism worktree.setup: ";

fn start(worktree: &str) -> String {
    format!("{START}{worktree}")
}

const END: &str = "# Asterism worktree.setup end";

/// ファイルのパス（作業ツリーからの相対）を、その名前のファイルだけに当たる無視の行にする。
/// `[id]` などをパターンとして読ませない（当たらずに、コピーした .env が「全部コミット」に入るため）。頭の `/` で本体の一番上に固定する
pub fn literal_line(rel: &str) -> String {
    let mut out = String::from("/");
    for c in rel.trim_start_matches("./").chars() {
        if matches!(c, '[' | ']' | '*' | '?' | '\\' | '!' | '#') {
            out.push('\\');
        }
        out.push(c);
    }
    // 終わりの空白は git が捨てるので逃がす
    if out.ends_with(' ') {
        out.pop();
        out.push_str("\\ ");
    }
    out
}

/// `worktree` の区画を、`lines` で置き換える（無ければ末尾に足す）。`lines` が空なら区画を消す。
pub fn with_block(old: &str, worktree: &str, lines: &[String]) -> String {
    let mut text = without_block(old, worktree);
    if lines.is_empty() {
        return text;
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("{}\n{}\n{END}\n", start(worktree), lines.join("\n")));
    text
}

/// `worktree` の区画を消す。終わりの印が無い（手で壊した）区画は、始まりの印の行だけを消す
/// （次の区画の始まりより先の終わりの印は、その区画のもの。後ろの別のワークツリーの区画まで消さない）。
pub fn without_block(old: &str, worktree: &str) -> String {
    let head = start(worktree);
    let mut out = vec![];
    let mut lines = old.lines().peekable();
    while let Some(line) = lines.next() {
        if line != head {
            out.push(line);
            continue;
        }
        let rest: Vec<&str> = lines.clone().collect();
        let stop = rest.iter().position(|l| *l == END || l.starts_with(START));
        if let Some(end) = stop.filter(|&i| rest[i] == END) {
            for _ in 0..=end {
                lines.next();
            }
        }
    }
    let mut text = out.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_per_worktree_and_removing_one_keeps_the_rest() {
        let user = "# 利用者の行\n*.log\n";
        let a = with_block(user, "/w/a", &["/.env.local".into(), "/node_modules".into()]);
        let ab = with_block(&a, "/w/b", &["/.env.local".into()]);
        assert_eq!(ab.matches("/.env.local\n").count(), 2, "同じ行も区画ごとに持つ");
        let b_only = without_block(&ab, "/w/a");
        assert_eq!(b_only, format!("{user}# Asterism worktree.setup: /w/b\n/.env.local\n{END}\n"));
        assert_eq!(without_block(&b_only, "/w/b"), user, "利用者の行は残る");
        assert_eq!(with_block(&a, "/w/a", &["/x".into()]).matches("/w/a").count(), 1, "同じワークツリーは置き換える");
        assert_eq!(
            without_block("x\n# Asterism worktree.setup: /w/a\n/y\n", "/w/a"),
            "x\n/y\n",
            "終わりの印が無ければ始まりの行だけ"
        );
        assert_eq!(
            without_block(
                &format!("# Asterism worktree.setup: /w/a\n/y\n{}", with_block("", "/w/b", &["/.env.local".into()])),
                "/w/a"
            ),
            format!("/y\n# Asterism worktree.setup: /w/b\n/.env.local\n{END}\n"),
            "終わりの印が欠けた区画を消しても、後ろの別の区画は残す"
        );
        assert_eq!(
            with_block("no-newline", "/w/a", &["/z".into()]),
            format!("no-newline\n# Asterism worktree.setup: /w/a\n/z\n{END}\n")
        );
    }

    #[test]
    fn literal_lines_escape_pattern_characters() {
        assert_eq!(super::literal_line("apps/[id]/.env"), "/apps/\\[id\\]/.env");
        assert_eq!(super::literal_line("./a*b?.txt"), "/a\\*b\\?.txt");
        assert_eq!(super::literal_line(".env.local"), "/.env.local");
    }
}
