//! 画面の文字から、エージェント（Claude Code・Codex）の承認の画面が出ているかを見分ける。
//! フックや端末の合図が承認待ちを知らせていないとき（届く前・取りこぼし）に、貼り付けと Enter で答えてしまわないための、断る側だけの判定
//! （当たらないことを「承認待ちでない」根拠にしない）。
//! 当てる文は Claude Code 2.1.353・Codex 0.178.0 の実行ファイルの中の文で確かめた。

/// 問いの書き出し（Claude: `Do you want to proceed?`・`Do you want to make this edit to …?`、
/// Codex: `Would you like to run the following command?`・`Do you want to approve network access to …?` など。後ろは組み立てられる）
const QUESTIONS: [&str; 2] = ["doyouwantto", "wouldyouliketo"];

/// 承認の画面の選択肢（空白を除き、小文字にしたもの）。
const CHOICES: [&str; 7] = [
    "no,andtellclaudewhattododifferently",
    "deny,andtellclaudewhattododifferently",
    "yes,anddon'taskagain",
    "no,andtellcodexwhattododifferently",
    "no,continuewithoutrunningit",
    "yes,proceed",
    "yes,justthisonce",
];

/// 選択肢を探す、画面の下からの行数（空行を除く）。選択肢はいつも画面の下に出る（上に残った古い会話の引用では断らない）
const CHOICE_LINES: usize = 8;

/// 画面（行ごとの文字）に承認の画面が出ているか: 下の数行に選択肢があり、その上に問いがある。
/// 空白は比べない（Codex はセルの差分で描くので、写した文字から空白が落ちることがある）。
pub fn shows_approval(screen: &str) -> bool {
    let lines: Vec<String> = screen.lines().map(compact).filter(|l| !l.is_empty()).collect();
    let bottom = lines.len().saturating_sub(CHOICE_LINES);
    let Some(choice) = (bottom..lines.len()).rev().find(|&i| CHOICES.iter().any(|c| lines[i].contains(c))) else {
        return false;
    };
    lines[..=choice].iter().any(|l| QUESTIONS.iter().any(|q| l.contains(q)))
}

fn compact(line: &str) -> String {
    line.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == '’' { '\'' } else { c })
        .collect::<String>()
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_and_codex_approval_prompts() {
        let claude = "╭──────────────╮\n│ Bash command │\n│   rm -rf build │\n│ Do you want to proceed? │\n│ ❯ 1. Yes │\n│   2. Yes, and don’t ask again for rm commands │\n│   3. No, and tell Claude what to do differently (esc) │\n╰──────────────╯\n";
        assert!(shows_approval(claude));
        // Codex は空白が落ちることがある。長いコマンドで問いが上に離れていても見分ける
        let long: String = (0..20).map(|i| format!("  echo {i}\n")).collect();
        let codex = format!(
            "Would you like to run the following command?\n{long}› 1. Yes, proceed (y)\n  2. No,andtellCodexwhattododifferently (esc)\n\nPress enter to confirm or esc to cancel\n"
        );
        assert!(shows_approval(&codex));
    }

    #[test]
    fn a_question_or_choices_alone_or_an_answered_prompt_far_above_is_not_an_approval() {
        assert!(!shows_approval("Do you want to proceed?\n> "), "選択肢が無い");
        assert!(!shows_approval("❯ 1. Yes, proceed\n"), "問いが無い");
        let scrolled: String = (0..10).map(|i| format!("output {i}\n")).collect();
        assert!(
            !shows_approval(&format!(
                "Do you want to proceed?\n3. No, and tell Claude what to do differently\n{scrolled}> "
            )),
            "答えた後に流れて上に残った画面では断らない"
        );
        assert!(!shows_approval(""));
    }
}
