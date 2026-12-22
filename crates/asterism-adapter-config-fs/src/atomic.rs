use std::{fs, io, path::Path};

/// 同じディレクトリに一時ファイルを書いてから rename する。途中で落ちても元のファイルは壊れない。
pub fn atomic_write(path: &Path, content: &str) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::other("親ディレクトリがない"))?;
    fs::create_dir_all(dir)?;
    let name = path.file_name().ok_or_else(|| io::Error::other("ファイル名がない"))?;
    let tmp = dir.join(format!(".{}.tmp-{}", name.to_string_lossy(), std::process::id()));
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)
}
