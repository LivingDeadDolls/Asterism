use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

/// 一時ファイルの名前を、同じプロセスの中でも書くたびに変える
static SEQ: AtomicU64 = AtomicU64::new(0);

/// 同じディレクトリに一時ファイルを書いてから rename する。途中で落ちても元のファイルは壊れない。
pub fn atomic_write(path: &Path, content: &str) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::other("親ディレクトリがない"))?;
    fs::create_dir_all(dir)?;
    let name = path.file_name().ok_or_else(|| io::Error::other("ファイル名がない"))?;
    let tmp = dir.join(format!(
        ".{}.tmp-{}-{}",
        name.to_string_lossy(),
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    // 一時ファイルは自分だけが読める形で作り、元のファイルがあればその権限を引き継ぐ（利用者が絞った権限を、保存で広げない）
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .and_then(|mut f| f.write_all(content.as_bytes()))
        .and_then(|()| match fs::metadata(path) {
            Ok(old) => fs::set_permissions(&tmp, old.permissions()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        });
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, path)
}

/// 同じファイルの「読んで・変えて・書く」を、プロセスをまたいで 1 つずつにする（画面と CLI が同時に書いても、先に書いた変更を消さない）。
/// ロックのファイルは一時フォルダに置く（リポジトリの中に .lock を作らないため）。f を抜けたら外れる
pub fn with_lock<T>(path: &Path, f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    let mut h = DefaultHasher::new();
    // 同じファイルを別の書き方（リンク越し・相対）で開いても同じロックになるよう、親フォルダの実体で決める（まだ無ければ書かれたまま）
    let real = path.parent().and_then(|d| d.canonicalize().ok()).zip(path.file_name()).map(|(d, n)| d.join(n));
    real.as_deref().unwrap_or(path).hash(&mut h);
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(std::env::temp_dir().join(format!("asterism-config-{:016x}.lock", h.finish())))?;
    lock.lock()?;
    f()
}

/// ファイルがなければ `content` で作る。在るかどうかの確かめも `with_lock` の中で行う（同時に CLI が書いた設定を空で上書きしない）
pub fn write_if_missing(path: &Path, content: &str) -> io::Result<()> {
    with_lock(path, || if path.exists() { Ok(()) } else { atomic_write(path, content) })
}

#[cfg(test)]
mod tests {
    use std::{sync::Arc, thread};

    use super::*;

    #[test]
    fn saving_keeps_the_permissions_of_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("c.toml");
        fs::write(&file, "a = 1\n").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        atomic_write(&file, "a = 2\n").unwrap();
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        let new = dir.path().join("n.toml");
        atomic_write(&new, "").unwrap();
        assert_eq!(fs::metadata(&new).unwrap().permissions().mode() & 0o077, 0, "新しく作るものは自分だけ");
    }

    #[test]
    fn concurrent_read_modify_write_keeps_every_change() {
        let dir = tempfile::tempdir().unwrap();
        let file = Arc::new(dir.path().join("n.txt"));
        fs::write(&*file, "").unwrap();
        let handles: Vec<_> = (0..8)
            .map(|i| {
                let file = file.clone();
                thread::spawn(move || {
                    with_lock(&file, || {
                        let text = fs::read_to_string(&*file)?;
                        atomic_write(&file, &format!("{text}{i}\n"))
                    })
                    .unwrap()
                })
            })
            .collect();
        handles.into_iter().for_each(|h| h.join().unwrap());
        assert_eq!(fs::read_to_string(&*file).unwrap().lines().count(), 8, "どの書き込みも消えない");
    }
}
