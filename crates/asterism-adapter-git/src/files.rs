//! asterism-scm の port（`TreeFiles`）の実装。作業ツリーのファイルを作る・名前を変える。

use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

use asterism_scm::files::TreeFiles;

use crate::{cli::GitCli, setup::through_symlink};

impl TreeFiles for GitCli {
    fn create(&self, dir: &Path, file: &str, folder: bool) -> Result<(), String> {
        let path = target(&self.check_top(dir)?, file)?;
        // create_new は、あれば（リンクでも）失敗する。上書きしない
        let made = if folder { fs::create_dir(&path) } else { fs::File::create_new(&path).map(drop) };
        made.map_err(|e| format!("{file} を作成できません: {e}"))
    }

    fn rename(&self, dir: &Path, from: &str, to: &str) -> Result<(), String> {
        let dir = self.check_top(dir)?;
        let (src, dst) = (target(&dir, from)?, target(&dir, to)?);
        let was = src.symlink_metadata().map_err(|e| format!("{from} が見つかりません: {e}"))?;
        // fs::rename は移す先を黙って上書きするので断る。大文字小文字だけ違う同じもの（macOS）は変えてよい
        if let Ok(m) = dst.symlink_metadata()
            && (m.dev(), m.ino()) != (was.dev(), was.ino())
        {
            return Err(format!("{to} はすでに存在します"));
        }
        fs::rename(&src, &dst).map_err(|e| format!("{from} の名前を変更できません: {e}"))
    }
}

/// 作業ツリーの中のパス。途中のフォルダがリンクなら断る（リンクの先は作業ツリーの外のことがある）
fn target(dir: &Path, rel: &str) -> Result<PathBuf, String> {
    if Path::new(rel).parent().is_some_and(|p| through_symlink(dir, p)) {
        return Err(format!("{rel} はシンボリックリンクのフォルダの下にあるため、操作しません"));
    }
    Ok(dir.join(rel))
}
