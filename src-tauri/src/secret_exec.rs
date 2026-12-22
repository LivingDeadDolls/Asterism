//! `keychain:` を含む MCP サーバー・エージェントを起動する入口 `<home>/agent-hooks/secret-exec` を書く（起動時に毎回）。
//! 同梱の CLI の `secret exec` を絶対パスで呼ぶだけのスクリプト。画面はこの場所だけを知る（CLI の場所はアプリを動かすと変わる）。

use std::{
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

/// 書く場所（画面の `ui/src/domain/agent-launch.ts` の `SECRET_EXEC` と同じ）。
pub fn path(home: &Path) -> PathBuf {
    home.join("agent-hooks").join("secret-exec")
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
    format!("#!/bin/sh\nexec {quoted} secret exec -- \"$@\"\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_runs_the_bundled_cli_with_the_arguments() {
        let s = script(Path::new("/Apps/It's Asterism.app/Contents/MacOS/asterism"));
        assert_eq!(s, "#!/bin/sh\nexec '/Apps/It'\\''s Asterism.app/Contents/MacOS/asterism' secret exec -- \"$@\"\n");
    }
}
