/// コマンド ID が名前空間つき（`<名前空間>.<名前>`、点で区切った 2 つ以上の英数字の並び）か。
/// 例: `task.markDone`、`layout.apply`、プラグインなら `<名前>.<コマンド>`。
pub fn is_valid_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    parts.len() >= 2
        && parts.iter().all(|p| {
            p.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::is_valid_id;

    #[test]
    fn ids_need_a_namespace() {
        for ok in ["task.markDone", "layout.apply", "my-plugin.do_it", "a.b.c"] {
            assert!(is_valid_id(ok), "{ok}");
        }
        for bad in ["markDone", "", "task.", ".x", "task..x", "task.1", "task.focus.1x", "タスク.開く", "-"] {
            assert!(!is_valid_id(bad), "{bad}");
        }
    }
}
