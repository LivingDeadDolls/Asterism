//! パスのシンボリックリンクをたどった実体（承認ルールで、作業フォルダの中のリンクから外のファイルを指す要求を「外」と判定するため）。

use std::path::{Component, Path, PathBuf};

/// `path`（相対なら `base` から）の実体。まだ無いファイルは、在る一番深い親までをたどって残りをつなぐ。
/// `..` を含むものはたどらずにそのまま返す（承認の側で外とみなす）。
pub fn real_path(path: &Path, base: &Path) -> PathBuf {
    let full = if path.is_absolute() { path.to_path_buf() } else { base.join(path) };
    if full.components().any(|c| c == Component::ParentDir) {
        return full;
    }
    let mut rest = Vec::new();
    let mut cur = full.as_path();
    loop {
        if let Ok(real) = cur.canonicalize() {
            return rest.iter().rev().fold(real, |acc, name| acc.join(name));
        }
        match (cur.parent(), cur.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_os_string());
                cur = parent;
            }
            _ => return full,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn links_inside_the_folder_resolve_to_their_target() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let (work, outside) = (root.join("work"), root.join("outside"));
        fs::create_dir_all(work.join("src")).unwrap();
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, work.join("src/link")).unwrap();

        assert_eq!(
            real_path(&work.join("src/link/new.txt"), &work),
            outside.join("new.txt"),
            "まだ無いファイルもリンクの先"
        );
        assert_eq!(real_path(Path::new("src/a/b.ts"), &work), work.join("src/a/b.ts"), "相対は base から");
        assert_eq!(real_path(&work.join("src/../x"), &work), work.join("src/../x"), "`..` はたどらない");
    }
}
