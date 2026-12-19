use std::path::{Component, Path};

/// フロントから来たパスを、ゴミ箱に移してよいかを確かめる。
/// 絶対パスで、実在するフォルダかファイルで（プロジェクトのフォルダと、エクスプローラーのファイル）、`..` を含まず、ルートやホームそのものではなく、浅すぎない（/Users/name/x 以上）こと。
pub fn check_removable(path: &Path, home: Option<&Path>) -> Result<(), String> {
    if !path.is_absolute() {
        return Err("絶対パスではありません".into());
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("`..` を含むパスは削除できません".into());
    }
    if path.components().count() < 4 {
        return Err("このフォルダは削除できません（階層が浅すぎます）".into());
    }
    if home.is_some_and(|h| h == path) {
        return Err("ホームフォルダは削除できません".into());
    }
    // リンクはたどらない（リンクそのものを移す）
    if path.symlink_metadata().is_err() {
        return Err("ファイル・フォルダが見つかりません".into());
    }
    Ok(())
}

/// フォルダ・ファイルをゴミ箱に移す（完全には消さないので、Finder から戻せる）。
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    check_removable(path, home.as_deref())?;
    // リンクはリンクそのものを外す（先には触らない。ゴミ箱へ移す方法が先を移さないと確かめられないため）
    if path.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
        return std::fs::remove_file(path).map_err(|e| format!("シンボリックリンクを削除できませんでした: {e}"));
    }
    trash::delete(path).map_err(|e| format!("ゴミ箱に移動できませんでした: {e}"))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::check_removable;

    #[test]
    fn refuses_dangerous_paths() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir(&project).unwrap();
        let home = Path::new("/Users/someone");

        assert!(check_removable(&project, Some(home)).is_ok());
        std::fs::write(project.join("a.ts"), "").unwrap();
        assert!(check_removable(&project.join("a.ts"), Some(home)).is_ok());
        assert!(check_removable(Path::new("relative/dir"), Some(home)).is_err());
        assert!(check_removable(Path::new("/"), Some(home)).is_err());
        assert!(check_removable(Path::new("/Users"), Some(home)).is_err());
        assert!(check_removable(home, Some(home)).is_err());
        assert!(check_removable(&project.join("../proj"), Some(home)).is_err());
        assert!(check_removable(&dir.path().join("missing"), Some(home)).is_err());
    }

    #[test]
    fn a_link_is_removed_by_itself_and_its_target_stays() {
        let dir = tempfile::tempdir().unwrap();
        let (target, link) = (dir.path().join("a/b/target"), dir.path().join("a/b/link"));
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("keep.txt"), "x").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        super::move_to_trash(&link).unwrap();
        assert!(link.symlink_metadata().is_err() && target.join("keep.txt").exists());
    }
}
