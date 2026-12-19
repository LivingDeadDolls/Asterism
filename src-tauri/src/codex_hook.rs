//! Codex の TUI のフックが呼ぶ入口 `<home>/agent-hooks/codex-hook` を書く（起動時に毎回）。
//! 同梱の CLI の `hook codex` を絶対パスで呼ぶだけのスクリプト。画面は起動の引数（`-c hooks.…`）でこの場所だけを渡す
//! （Codex はフックのコマンドの文字列で信頼を見るので、CLI の場所が変わっても文字列を変えないため）。

use std::{
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

/// 書く場所（画面の `ui/src/domain/agent-command-line.ts` の `CODEX_HOOK` と同じ）。
pub fn path(home: &Path) -> PathBuf {
    home.join("agent-hooks").join("codex-hook")
}

pub fn write(home: &Path) -> std::io::Result<PathBuf> {
    let cli = std::env::current_exe()?.with_file_name("asterism");
    let file = path(home);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&file, script(&cli))?;
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))?;
    Ok(file)
}

fn script(cli: &Path) -> String {
    let quoted = format!("'{}'", cli.display().to_string().replace('\'', "'\\''"));
    format!("#!/bin/sh\nexec {quoted} hook codex \"$@\"\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_runs_the_bundled_cli_for_codex() {
        let s = script(Path::new("/Apps/It's Asterism.app/Contents/MacOS/asterism"));
        assert_eq!(s, "#!/bin/sh\nexec '/Apps/It'\\''s Asterism.app/Contents/MacOS/asterism' hook codex \"$@\"\n");
    }
}
