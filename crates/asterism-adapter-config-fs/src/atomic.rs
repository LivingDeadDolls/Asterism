use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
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
    if let Err(e) = fs::write(&tmp, content) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, path)
}

/// 同じファイルの「読んで・変えて・書く」を、プロセスをまたいで 1 つずつにする（画面と CLI が同時に書いても、先に書いた変更を消さない）。
/// ロックのファイルは一時フォルダに置く（リポジトリの中に .lock を作らないため）。f を抜けたら外れる
pub fn with_lock<T>(path: &Path, f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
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
