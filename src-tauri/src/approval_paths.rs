//! 承認ルールと比べる要求のパス（組み立てだけ。実体のたどり方は asterism-adapter-repo-fs、相対への直し方は asterism-approval）。

use std::path::Path;

use asterism_adapter_repo_fs::real_path::real_path;
use asterism_approval::extract::{collapse_parents, relative_paths};

/// 要求のパスを、作業フォルダ `base` からの相対で返す。リンクをたどった実体と、書かれたままの場所の両方を入れる:
/// - 実体: 作業フォルダの中のリンクから外を指すパスを「外」とみなし、allow に一致させない
/// - 書かれたまま: リンクで置いた `.env` などにも、相対で書いた deny / ask（`.env*`）を効かせる。`..` は字面で畳む
///   （`src/../.env` にも効かせる。実体の側は `..` を残すので、allow には一致しない）
pub fn request_paths(paths: &[&str], base: &Path) -> Vec<String> {
    let real_base = real_path(base, base);
    let real: Vec<String> =
        paths.iter().map(|p| real_path(Path::new(p), base).to_string_lossy().into_owned()).collect();
    let mut out = relative_paths(&real, &real_base);
    for p in paths.iter().flat_map(|p| as_written(p, base, &real_base)) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// 書かれたままの場所の、作業フォルダからの相対（外なら絶対パス。外のときは書かれたままの綴りも残す）
fn as_written(path: &str, base: &Path, real_base: &Path) -> Vec<String> {
    let written = collapse_parents(&base.join(path));
    let as_is = relative_paths(&[written.to_string_lossy().into_owned()], base).remove(0);
    if written.starts_with(base) {
        return vec![as_is];
    }
    // 作業フォルダと要求の片方だけがリンク越しの綴り（/link/work と /real/work）。親のフォルダだけを実体にして比べ、
    // 名前（リンクで置いた `.env` など）は書かれたまま残す。それでも外なら絶対パスのまま（allow に一致しない）
    let in_real = match (written.parent(), written.file_name()) {
        (Some(dir), Some(name)) => real_path(dir, base).join(name),
        _ => written,
    };
    let rel = relative_paths(&[in_real.to_string_lossy().into_owned()], real_base).remove(0);
    // 親を実体にしても外なら、書かれたままの綴りも比べる（/etc/** のようにリンクを通る綴りで書いた deny・ask を効かせる。
    // 絶対パスが 1 つでもあれば allow は一致しないので、allow は広がらない）
    if rel.starts_with('/') && rel != as_is { vec![rel, as_is] } else { vec![rel] }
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

    #[test]
    fn a_work_folder_reached_through_a_link_stays_relative_both_ways() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let real = root.join("real");
        fs::create_dir_all(real.join("src")).unwrap();
        std::os::unix::fs::symlink(&real, root.join("link")).unwrap();
        let file = |top: &str| root.join(top).join("src/a.ts").to_string_lossy().into_owned();
        // 作業フォルダがリンク越しで、要求が実体の綴り。逆も
        assert_eq!(request_paths(&[&file("real")], &root.join("link")), ["src/a.ts"]);
        assert_eq!(request_paths(&[&file("link")], &real), ["src/a.ts"]);
        assert!(request_paths(&["/elsewhere/a.ts"], &real).iter().all(|p| p.starts_with('/')), "外は外のまま");
        // 外のパスはリンクを通る書かれたままの綴りも残す（その綴りで書いた絶対パスの deny を効かせる）
        let outside = request_paths(&[root.join("link/../link/src/a.ts").to_str().unwrap()], &root.join("other"));
        assert!(outside.contains(&root.join("link/src/a.ts").to_string_lossy().into_owned()), "{outside:?}");
        assert!(outside.contains(&root.join("real/src/a.ts").to_string_lossy().into_owned()), "{outside:?}");
    }
}
