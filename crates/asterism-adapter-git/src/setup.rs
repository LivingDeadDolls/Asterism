//! ワークツリーを作った直後の準備（設定 `worktree.setup`）。コピー元はリポジトリの中、コピー先はワークツリーの中に限る。

use std::{
    fs,
    path::{Component, Path, PathBuf},
    process::Command,
};

use asterism_worktree::git::{CommandRun, Setup, SetupReport};
use globset::{Glob, GlobSetBuilder};

/// コピーの glob で探すときに入らないフォルダ（大きい・git の中身）
const SKIP_DIRS: [&str; 3] = [".git", "node_modules", "target"];
/// コピーの glob で探す深さ。
// shortcut: 深いところの .env などは拾わない。要るようになったら glob のリテラルの前置き（例: apps/web/）から探す
const MAX_DEPTH: usize = 4;
/// コマンドの出力は末尾だけ残す（文字数）
const OUTPUT_TAIL: usize = 2000;

/// 準備を流す。`after_files` はコピーとリンクの後、コマンドの前に呼ぶ（失敗したらコマンドは流さない）
pub fn run_setup(
    root: &Path,
    path: &Path,
    setup: &Setup,
    after_files: impl FnOnce(&SetupReport) -> Result<(), String>,
) -> SetupReport {
    let mut report = SetupReport::default();
    let placed =
        copy(root, path, &setup.copy, &mut report).and_then(|()| link(root, path, &setup.symlink, &mut report));
    // 途中で失敗しても、それまでに置いたものは無視させる（置いたまま「全部コミット」に入らないように）
    let ignored = after_files(&report);
    if let Err(e) = placed.and(ignored) {
        report.error = Some(e);
        return report;
    }
    for command in &setup.commands {
        let run = run_command(path, command);
        let ok = run.ok;
        report.ran.push(run);
        if !ok {
            report.error = Some(format!("セットアップのコマンドが失敗しました: {command}"));
            break;
        }
    }
    report
}

/// リポジトリの中を指す相対パスか（`..` や絶対パスは外に出られるので受け付けない）。
fn inside(rel: &str) -> bool {
    let p = Path::new(rel);
    !rel.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// ワークツリーの中の `rel` に行くまでに、シンボリックリンクを通るか（末端を含む。無い階層はそこで止める）。
/// 通るなら書かない（分岐元のチェックアウトにあるリンクを辿って、ワークツリーの外に書かないように）
pub(crate) fn through_symlink(base: &Path, rel: &Path) -> bool {
    let mut at = base.to_path_buf();
    for part in rel.components() {
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(m) if m.file_type().is_symlink() => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
    false
}

fn copy(root: &Path, path: &Path, globs: &[String], report: &mut SetupReport) -> Result<(), String> {
    if globs.is_empty() {
        return Ok(());
    }
    let mut set = GlobSetBuilder::new();
    for g in globs {
        if !inside(g) {
            return Err(format!("コピーの glob にはリポジトリの中を指定してください: {g}"));
        }
        set.add(Glob::new(g).map_err(|e| format!("コピーの glob を読み取れません: {g}: {e}"))?);
    }
    let set = set.build().map_err(|e| e.to_string())?;
    let mut found = vec![];
    walk(root, root, 0, &mut found);
    for rel in found.into_iter().filter(|rel| set.is_match(rel)) {
        let dst = path.join(&rel);
        // ワークツリーにもうあるファイル（git が置いたもの）は上書きしない。リンクを通る先にも書かない
        if dst.exists() || through_symlink(path, &rel) {
            continue;
        }
        if let Some(dir) = dst.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        if let Err(e) = fs::copy(root.join(&rel), &dst) {
            // 書きかけで止まった写しを残さない（無視させる前なので、残ると「全部コミット」に入る）。もとは無かった場所なので消してよい
            let _ = fs::remove_file(&dst);
            return Err(format!("{} をコピーできません: {e}", rel.display()));
        }
        report.copied.push(rel.to_string_lossy().into_owned());
    }
    Ok(())
}

/// `dir` の下のファイルを、`root` からの相対パスで集める（シンボリックリンクは辿らない）。
fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let Ok(kind) = e.file_type() else { continue };
        let p = e.path();
        if kind.is_dir() && depth < MAX_DEPTH && !SKIP_DIRS.iter().any(|s| e.file_name() == *s) {
            // サブモジュール・入れ子のリポジトリには入らない（中のパスは git check-ignore が受け付けず、準備が全部失敗する）
            if !p.join(".git").exists() {
                walk(root, &p, depth + 1, out);
            }
        } else if kind.is_file()
            && let Ok(rel) = p.strip_prefix(root)
        {
            out.push(rel.to_path_buf());
        }
    }
}

fn link(root: &Path, path: &Path, dirs: &[String], report: &mut SetupReport) -> Result<(), String> {
    for d in dirs {
        if !inside(d) {
            return Err(format!("リンクするフォルダにはリポジトリの中を指定してください: {d}"));
        }
        // 末尾の / は落とす（`node_modules/` のままだとリンク自体を作れず、無視の行・後片付けとも名前が合わない）
        let d = &d.trim_end_matches('/').to_string();
        let (src, dst) = (root.join(d), path.join(d));
        if !src.is_dir() || dst.exists() || through_symlink(path, Path::new(d)) {
            continue;
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::os::unix::fs::symlink(&src, &dst).map_err(|e| format!("{d} をリンクできません: {e}"))?;
        report.linked.push(d.clone());
    }
    Ok(())
}

fn run_command(path: &Path, command: &str) -> CommandRun {
    match Command::new("sh").arg("-c").arg(command).current_dir(path).output() {
        Ok(out) => {
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let tail: String = text.chars().rev().take(OUTPUT_TAIL).collect::<Vec<_>>().into_iter().rev().collect();
            CommandRun { command: command.into(), ok: out.status.success(), output: tail }
        }
        Err(e) => CommandRun { command: command.into(), ok: false, output: e.to_string() },
    }
}
