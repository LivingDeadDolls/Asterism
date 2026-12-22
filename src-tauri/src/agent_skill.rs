//! エージェントが Asterism を操作するためのスキル（`skills/asterism/SKILL.md`）を、起動時にエージェントのスキルの置き場所に書く
//! （組み立てだけ）。置き場所は、すでにあるものだけ: `~/.claude/skills`（Claude Code）・`~/.codex/skills`（Codex）・`~/.agents/skills`。
//! 同梱の CLI の絶対パスを埋め込む（アプリを動かしても、次の起動で書き直す）。利用者が印の行を消したファイルは書き換えない。

use std::path::{Path, PathBuf};

const TEMPLATE: &str = include_str!("../skills/asterism/SKILL.md");
const MARK: &str = "<!-- asterism-skill:";

/// スキルを書いた場所を返す。確認用のホーム（ASTERISM_HOME）で動かしているときは書かない（利用者のスキルを開発中の CLI で上書きしないように）。
pub fn install(user_home: &Path, testing: bool) -> Vec<PathBuf> {
    if testing {
        return vec![];
    }
    let Ok(cli) = std::env::current_exe().map(|e| e.with_file_name("asterism")) else { return vec![] };
    let text = render(&cli);
    [".claude/skills", ".codex/skills", ".agents/skills"]
        .iter()
        .map(|d| user_home.join(d))
        .filter(|d| d.is_dir())
        .filter_map(|d| write(&d.join("asterism").join("SKILL.md"), &text).then(|| d.join("asterism")))
        .collect()
}

fn render(cli: &Path) -> String {
    TEMPLATE.replace("{{CLI}}", &cli.display().to_string())
}

/// 無いか、Asterism が書いた（印の行がある）ものだけ書く。中身が同じなら書かない。
fn write(file: &Path, text: &str) -> bool {
    match std::fs::read_to_string(file) {
        Ok(old) if old == text => return true,
        Ok(old) if !old.contains(MARK) => return false,
        Ok(_) => {}
        // 無いときだけ新しく作る。読めない（文字コード・権限）ものは、利用者のファイルかもしれないので触らない
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return false,
    }
    file.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(file, text).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_skill_file_is_left_alone() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join(".claude/skills/asterism/SKILL.md");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, [0xff, 0xfe, b'x']).unwrap();
        install(home.path(), false);
        assert_eq!(std::fs::read(&file).unwrap(), [0xff, 0xfe, b'x'], "読めないファイルは書き換えない");
    }

    #[test]
    fn writes_only_where_skills_live_and_keeps_files_the_user_took_over() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".claude/skills")).unwrap();
        std::fs::create_dir_all(home.path().join(".codex/skills/asterism")).unwrap();
        std::fs::write(home.path().join(".codex/skills/asterism/SKILL.md"), "利用者が書き換えた\n").unwrap();
        let written = install(home.path(), false);
        assert_eq!(written, [home.path().join(".claude/skills/asterism")], "無い置き場所（.agents）には作らない");
        let text = std::fs::read_to_string(home.path().join(".claude/skills/asterism/SKILL.md")).unwrap();
        assert!(text.starts_with("---\nname: asterism\n") && !text.contains("{{CLI}}") && text.contains(MARK));
        assert_eq!(
            std::fs::read_to_string(home.path().join(".codex/skills/asterism/SKILL.md")).unwrap(),
            "利用者が書き換えた\n"
        );
        assert!(install(home.path(), true).is_empty(), "確認用のホームでは書かない");
    }
}
