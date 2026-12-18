/// タスク名から slug を作る。英数字だけを残し、ほかは `-` でつなぐ（ui/src/domain/slug.ts と同じ規則）。
/// 英数字が 1 つもない名前は空文字を返す。
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed: String = out.trim_matches('-').chars().take(48).collect();
    trimmed.trim_end_matches('-').to_string()
}

/// 既存と重ならない slug（重なれば -2, -3 … を付ける）。
pub fn unique_slug(base: &str, taken: &[&str]) -> String {
    if !taken.contains(&base) {
        return base.to_string();
    }
    (2..).map(|n| format!("{base}-{n}")).find(|s| !taken.contains(&s.as_str())).expect("いつかは空く")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_keeps_ascii_alphanumerics() {
        assert_eq!(slugify("Fix the Login redirect!"), "fix-the-login-redirect");
        assert_eq!(slugify("ログインを直す"), "");
        assert_eq!(slugify("--a__b--"), "a-b");
    }

    #[test]
    fn unique_slug_appends_a_number() {
        assert_eq!(unique_slug("task", &[]), "task");
        assert_eq!(unique_slug("task", &["task", "task-2"]), "task-3");
    }
}
