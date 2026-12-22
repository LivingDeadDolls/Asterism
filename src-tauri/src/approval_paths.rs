//! 承認ルールと比べる要求のパス（組み立てだけ。実体のたどり方は asterism-adapter-repo-fs、相対への直し方は asterism-approval）。

use std::path::Path;

use asterism_adapter_repo_fs::real_path::real_path;
use asterism_approval::extract::{collapse_parents, relative_paths};

/// 要求のパスを、作業フォルダ `base` からの相対で返す。リンクをたどった実体と、書かれたままの場所の両方を入れる:
/// - 実体: 作業フォルダの中のリンクから外を指すパスを「外」とみなし、allow に一致させない
/// - 書かれたまま: リンクで置いた `.env` などにも、相対で書いた deny / ask（`.env*`）を効かせる。`..` は字面で畳む
///   （`src/../.env` にも効かせる。実体の側は `..` を残すので、allow には一致しない）
pub fn request_paths(paths: &[&str], base: &Path) -> Vec<String> {
    let real: Vec<String> =
        paths.iter().map(|p| real_path(Path::new(p), base).to_string_lossy().into_owned()).collect();
    let as_written: Vec<String> =
        paths.iter().map(|p| collapse_parents(&base.join(p)).to_string_lossy().into_owned()).collect();
    let mut out = relative_paths(&real, &real_path(base, base));
    for p in relative_paths(&as_written, base) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_linked_file_is_both_outside_and_its_written_name() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let (work, outside) = (root.join("work"), root.join("outside"));
        fs::create_dir_all(&work).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join(".env"), "x").unwrap();
        std::os::unix::fs::symlink(outside.join(".env"), work.join(".env")).unwrap();
        let got = request_paths(&[work.join(".env").to_str().unwrap()], &work);
        assert_eq!(got, [outside.join(".env").to_string_lossy().into_owned(), ".env".to_string()]);
        assert_eq!(request_paths(&["src/a.ts"], &work), ["src/a.ts"], "リンクでなければ 1 つ");
        let up = request_paths(&["src/../.env"], &work);
        assert_eq!(up[1], ".env", "`..` を畳んだ書かれたままの場所にも deny を効かせる");
        assert!(up[0].starts_with('/') && up[0].contains(".."), "実体の側は外のまま: {up:?}");
    }
}
