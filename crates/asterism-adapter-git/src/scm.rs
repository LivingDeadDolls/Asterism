//! asterism-scm の port（`ScmGit`）の実装。git の生の出力を返し、読むのは asterism-scm。

use std::path::Path;

use asterism_scm::git::{Commit, DiffOptions, EMPTY_TREE, Operation, ScmGit, Side};

use crate::cli::GitCli;

/// 状態とコミットの一覧に出す、ベースからのコミットの上限。
const LOG_LIMIT: &str = "200";
/// 検索の出力と、まだ追加していないファイルの差分の大きさの上限（バイト。大きなログなどを丸ごとメモリに読まないように）
const OUTPUT_MAX: usize = 8 * 1024 * 1024;

impl ScmGit for GitCli {
    fn branch(&self, dir: &Path) -> Result<Option<String>, String> {
        let dir = self.check_top(dir)?;
        let out = self.run_bytes(&dir, &["symbolic-ref", "--short", "-q", "HEAD"], &[0, 1])?;
        let name = String::from_utf8_lossy(&out).trim().to_string();
        Ok((!name.is_empty()).then_some(name))
    }

    fn merge_base(&self, dir: &Path, base: &str) -> Result<Option<String>, String> {
        let dir = self.check_top(dir)?;
        if base.starts_with('-') || !self.has_commit(&dir, "HEAD") || !self.has_commit(&dir, base) {
            return Ok(None);
        }
        // 共通の祖先が無いと 1 で終わる
        let out = self.run_bytes(&dir, &["merge-base", base, "HEAD"], &[0, 1])?;
        let c = String::from_utf8_lossy(&out).trim().to_string();
        Ok((!c.is_empty()).then_some(c))
    }

    fn name_status(&self, dir: &Path, from: &str) -> Result<Vec<u8>, String> {
        let dir = self.check_top(dir)?;
        self.run_bytes(&dir, &["diff", "--no-ext-diff", "--no-color", "--name-status", "-z", "-M", from, "--"], &[0])
    }

    fn untracked(&self, dir: &Path) -> Result<Vec<String>, String> {
        let dir = self.check_top(dir)?;
        let out = self.run_bytes(&dir, &["ls-files", "--others", "--exclude-standard", "-z"], &[0])?;
        Ok(nul_list(&out))
    }

    fn files(&self, dir: &Path) -> Result<Vec<String>, String> {
        let dir = self.check_top(dir)?;
        let out = self.run_bytes(&dir, &["ls-files", "--cached", "--others", "--exclude-standard", "-z"], &[0])?;
        // 消したがまだコミットしていないファイルも --cached に出るので、今あるものだけ
        let mut files: Vec<String> =
            nul_list(&out).into_iter().filter(|f| dir.join(f).symlink_metadata().is_ok()).collect();
        // 中にファイルの無いフォルダ（エクスプローラーで作った直後など）は上の一覧に出ないので、末尾に / を付けて足す。
        // git は未追加のフォルダを 1 行にまとめ、無視されたファイルだけのフォルダや入れ子のリポジトリも出すので、
        // 一覧のファイルが無いフォルダを自分でたどり、本当に空のフォルダだけを足す
        let dirs = self.run_bytes(&dir, &["ls-files", "--others", "--exclude-standard", "--directory", "-z"], &[0])?;
        // 入れ子のリポジトリ（--others に nested/ の形で出る）は、空のフォルダに見せない（消すと中身ごと消える）
        files.retain(|f| !f.ends_with('/'));
        let (mut empty, mut seen) = (Vec::new(), 0);
        for d in nul_list(&dirs).iter().filter(|d| d.ends_with('/')) {
            empty_dirs(&dir, d.trim_end_matches('/'), &mut empty, &mut seen);
        }
        files.extend(empty);
        Ok(files)
    }

    fn grep(&self, dir: &Path, query: &str) -> Result<(Vec<u8>, bool), String> {
        let dir = self.check_top(dir)?;
        // 見つからないと 1 で終わる。-e で、- で始まる文字列もオプションと取り違えない
        // 利用者の設定（grep.column・color・submodule.recurse）で出力の形が変わらないよう、ここで決める
        let args = [
            "grep",
            "--no-recurse-submodules",
            "--no-column",
            "--no-color",
            "-z",
            "-n",
            "-I",
            "-i",
            "-F",
            "--untracked",
        ];
        let args: Vec<&str> = args.into_iter().chain(["-e", query]).collect();
        self.run_capped(&dir, &args, &[0, 1], OUTPUT_MAX)
    }

    fn file_diff(
        &self,
        dir: &Path,
        from: &str,
        file: &str,
        untracked: bool,
        opts: &DiffOptions,
    ) -> Result<String, String> {
        let dir = self.check_top(dir)?;
        let context = opts.context.map(|n| format!("-U{n}"));
        // 利用者の設定（diff.external・color・diff.suppressBlankEmpty）で出力の形が変わらないよう、ここで決める
        let mut args =
            vec!["--literal-pathspecs", "-c", "diff.suppressBlankEmpty=false", "diff", "--no-ext-diff", "--no-color"];
        args.extend(context.as_deref());
        if opts.ignore_whitespace {
            args.push("-w");
        }
        let out = if untracked {
            // 途中のフォルダがリンクなら読まない（リンクをたどって作業ツリーの外のファイルを出さないように）
            if Path::new(file).parent().is_some_and(|p| crate::setup::through_symlink(&dir, p)) {
                return Err(format!("{file} はシンボリックリンクのフォルダの下にあるため、読み込みません"));
            }
            // 入れ子のリポジトリ（`sub/`）はフォルダごと 1 つで出るので、中身の差は出さない
            if dir.join(file).symlink_metadata().is_ok_and(|m| m.is_dir()) {
                return Ok(String::new());
            }
            // 空のファイルとの差（差があると 1 で終わる）。インデックスには足さない
            args.extend(["--no-index", "--", "/dev/null", file]);
            // 大きなログなどは全部を読まない（バイナリは短い 1 行になるので、大きくても開ける）
            let (out, capped) = self.run_capped(&dir, &args, &[0, 1], OUTPUT_MAX)?;
            if capped {
                return Err(format!("{file} の差分は大きすぎるため表示しません"));
            }
            out
        } else {
            args.extend(["-M", from, "--"]);
            // 名前を変えたものは前の名前も渡す（-M で名前の変更として比べる）
            args.extend(opts.old_file.as_deref());
            args.push(file);
            self.run_bytes(&dir, &args, &[0])?
        };
        Ok(String::from_utf8_lossy(&out).into_owned())
    }

    fn status(&self, dir: &Path) -> Result<Vec<u8>, String> {
        let dir = self.check_top(dir)?;
        self.run_bytes(&dir, &["status", "--porcelain=v1", "-z", "-uall"], &[0])
    }

    fn staged_raw(&self, dir: &Path) -> Result<Vec<u8>, String> {
        let dir = self.check_top(dir)?;
        let head = if self.has_commit(&dir, "HEAD") { "HEAD" } else { EMPTY_TREE };
        self.run_bytes(&dir, &["diff-index", "--cached", "--raw", "-z", "--no-abbrev", head, "--"], &[0])
    }

    fn log(&self, dir: &Path, from: Option<&str>) -> Result<Vec<Commit>, String> {
        let dir = self.check_top(dir)?;
        if !self.has_commit(&dir, "HEAD") {
            return Ok(vec![]);
        }
        let range = from.map(|f| format!("{f}..HEAD")).unwrap_or_else(|| "HEAD".into());
        let out = self.run_bytes(
            &dir,
            &["log", "--no-show-signature", "-n", LOG_LIMIT, "--format=%h%x00%s%x00", &range, "--"],
            &[0],
        )?;
        let text = String::from_utf8_lossy(&out);
        let f: Vec<&str> = text.split('\0').map(|s| s.trim_start_matches('\n')).collect();
        Ok(f.chunks(2)
            .filter(|c| c.len() == 2 && !c[0].is_empty())
            .map(|c| Commit { hash: c[0].into(), subject: c[1].into() })
            .collect())
    }

    fn ahead_behind(&self, dir: &Path, base: &str) -> Result<(usize, usize), String> {
        let dir = self.check_top(dir)?;
        let out = self.run(&dir, &["rev-list", "--left-right", "--count", &format!("HEAD...{base}"), "--"])?;
        let mut n = out.split_whitespace().map(|s| s.parse::<usize>().unwrap_or(0));
        Ok((n.next().unwrap_or(0), n.next().unwrap_or(0)))
    }

    fn commit(&self, dir: &Path, message: &str, all: bool, amend: bool) -> Result<String, String> {
        let dir = self.check_top(dir)?;
        // 全部をステージしてからコミットに失敗したら、ステージを前の形に戻す（利用者が選んでいたステージを残す）。
        // 衝突の途中などで今のステージを木にできないときは、戻さない
        let before = if all { self.run(&dir, &["write-tree"]).ok() } else { None };
        if all {
            self.run(&dir, &["add", "-A"])?;
        }
        let mut args = vec!["commit", "-q"];
        if amend {
            args.push("--amend");
        }
        if amend && message.trim().is_empty() {
            args.push("--no-edit");
        } else {
            args.extend(["-m", message]);
        }
        if let Err(e) = self.run(&dir, &args) {
            if let Some(tree) = before
                // -m: 索引の印（skip-worktree・assume-unchanged）を残す（-m 無しは索引を木から作り直して印を落とす）。
                // -i: 作業ツリーと照らさない（フックがファイルを書き換えて失敗したときも戻す）
                && let Err(r) = self.run(&dir, &["read-tree", "-m", "-i", &tree])
            {
                return Err(format!("{e}（ステージを前の形に戻せませんでした: {r}）"));
            }
            return Err(e);
        }
        self.run(&dir, &["rev-parse", "--short", "HEAD"])
    }

    fn stage(&self, dir: &Path, files: &[String], stage: bool) -> Result<(), String> {
        let dir = self.check_top(dir)?;
        let paths = files.iter().map(String::as_str);
        // ファイル名はそのまま（`[id].ts` などをパターンとして読ませず、ほかのファイルを巻き込まない）
        if stage {
            // 消したファイルの場所に同じ名前のフォルダができているものは、そのファイルの削除だけをステージする
            // （add -A -- <名前> だと、選んでいないフォルダの中のファイルまで足す）
            let (gone, rest): (Vec<&str>, Vec<&str>) = paths.partition(|f| file_became_folder(&dir, f));
            if !gone.is_empty() {
                let rm: Vec<&str> = ["--literal-pathspecs", "rm", "-q", "--cached", "--ignore-unmatch", "--"]
                    .into_iter()
                    .chain(gone)
                    .collect();
                self.run(&dir, &rm)?;
            }
            if !rest.is_empty() {
                let args: Vec<&str> = ["--literal-pathspecs", "add", "-A", "--"].into_iter().chain(rest).collect();
                self.run(&dir, &args)?;
            }
            return Ok(());
        }
        // 消したファイルの場所にできたフォルダの中の変更がステージにあると、ファイルの削除だけは外せない
        // （ファイルとフォルダの中のパスは索引に同時に置けない。reset -- <名前> だとフォルダの中の変更まで外れる）
        for f in files.iter().filter(|f| file_became_folder(&dir, f)) {
            // -z: 日本語などの名前を引用させない（引用されると前置きが一致せず、断れない）
            let inside =
                self.run_bytes(&dir, &["--literal-pathspecs", "ls-files", "-z", "--cached", "--", f.as_str()], &[0])?;
            // 中の変更も一緒に外すなら断らない（全部の取り消しなど）
            if nul_list(&inside).iter().any(|l| l.starts_with(&format!("{f}/")) && !files.contains(l)) {
                return Err(format!(
                    "{f} の削除は、{f}/ の中のステージ済みの変更と一緒にしかステージングを解除できません。{f}/ の中も選択してください"
                ));
            }
        }
        // ステージを外す。まだコミットが 1 つも無いリポジトリでは HEAD が無いので、索引から外す
        // （ほかの理由で reset が失敗したときに rm --cached へ逃げると、コミット済みのファイルの削除をステージしてしまう）
        let args: &[&str] = if self.has_commit(&dir, "HEAD") {
            &["--literal-pathspecs", "reset", "-q", "--"]
        } else {
            // -f: ステージの後に編集したファイルも外す（--cached なので作業ツリーのファイルには触らない）
            &["--literal-pathspecs", "rm", "-q", "-r", "-f", "--cached", "--"]
        };
        let args: Vec<&str> = args.iter().copied().chain(paths).collect();
        self.run(&dir, &args).map(drop)
    }

    fn push(&self, dir: &Path, remote: &str) -> Result<(), String> {
        let dir = self.check_top(dir)?;
        // 今のブランチを同じ名前で。force はしない
        self.run(&dir, &["push", "-q", "-u", remote, "HEAD"]).map(|_| ())
    }

    fn operation(&self, dir: &Path) -> Result<Option<Operation>, String> {
        let dir = self.check_top(dir)?;
        // ワークツリーでは途中の操作の印がワークツリーごとの git のフォルダにあるので、--git-path で場所を聞く
        let exists = |name: &str| {
            self.run(&dir, &["rev-parse", "--git-path", name]).is_ok_and(|p| dir.join(p).symlink_metadata().is_ok())
        };
        // rebase-apply は git am でも作られる（applying があれば am なので、rebase とは扱わない）
        let rebase = exists("rebase-merge") || (exists("rebase-apply") && !exists("rebase-apply/applying"));
        Ok([
            (rebase, Operation::Rebase),
            (exists("MERGE_HEAD"), Operation::Merge),
            (exists("CHERRY_PICK_HEAD"), Operation::CherryPick),
            (exists("REVERT_HEAD"), Operation::Revert),
        ]
        .into_iter()
        .find_map(|(yes, op)| yes.then_some(op)))
    }

    fn operation_target(&self, dir: &Path, op: Operation) -> Result<String, String> {
        let dir = self.check_top(dir)?;
        // 印のファイルはワークツリーごとの git のフォルダにある（operation と同じく --git-path で場所を聞く）。無いものは空
        let read = |name: &str| {
            self.run(&dir, &["rev-parse", "--git-path", name])
                .ok()
                .and_then(|p| std::fs::read_to_string(dir.join(p)).ok())
                .unwrap_or_default()
        };
        Ok(match op {
            Operation::Merge => read("MERGE_HEAD"),
            Operation::CherryPick => read("CHERRY_PICK_HEAD"),
            Operation::Revert => read("REVERT_HEAD"),
            // 始めたブランチも入れる（rebase 中は HEAD がブランチに居ないので、同じ先端の別のブランチで始め直しても見分ける）
            Operation::Rebase => ["onto", "orig-head", "head-name"]
                .into_iter()
                .flat_map(|f| [format!("rebase-merge/{f}"), format!("rebase-apply/{f}")])
                .map(|f| read(&f))
                .collect(),
        })
    }

    fn unmerged(&self, dir: &Path) -> Result<Vec<u8>, String> {
        let dir = self.check_top(dir)?;
        self.run_bytes(&dir, &["ls-files", "-u", "-z"], &[0])
    }

    fn take_side(&self, dir: &Path, file: &str, side: Side) -> Result<(), String> {
        let dir = self.check_top(dir)?;
        // 索引の段（2 = ours、3 = theirs）。その段が無ければ、その側ではファイルが消えている
        let stage = match side {
            Side::Ours => "2",
            Side::Theirs => "3",
        };
        let unmerged = self.run_bytes(&dir, &["--literal-pathspecs", "ls-files", "-u", "-z", "--", file], &[0])?;
        let has = nul_list(&unmerged)
            .iter()
            .any(|l| l.split_once('\t').is_some_and(|(m, _)| m.ends_with(&format!(" {stage}"))));
        if !has {
            return self.run(&dir, &["--literal-pathspecs", "rm", "-q", "--", file]).map(drop);
        }
        let flag = if side == Side::Ours { "--ours" } else { "--theirs" };
        self.run(&dir, &["--literal-pathspecs", "checkout", flag, "--", file])?;
        self.run(&dir, &["--literal-pathspecs", "add", "--", file]).map(drop)
    }

    fn change_text(
        &self,
        dir: &Path,
        from: &str,
        cached: bool,
        exclude: &[String],
        max: usize,
    ) -> Result<(String, bool), String> {
        let top = self.check_top(dir)?;
        // 除くファイルは pathspec の印（top: 一番上から、glob: * は / を越えない・**/ はフォルダをまたぐ）で git に除かせる
        let excludes: Vec<String> =
            exclude.iter().filter(|p| !p.is_empty()).map(|p| format!(":(top,exclude,glob){p}")).collect();
        let mut args = vec!["diff", "--no-ext-diff", "--no-color", "--stat", "-p", "-M"];
        if cached {
            args.push("--cached");
        }
        args.extend([from, "--", "."]);
        args.extend(excludes.iter().map(String::as_str));
        let (mut out, mut capped) = self.run_capped(&top, &args, &[0], max)?;
        if !cached {
            let mut list = vec!["ls-files", "--others", "--exclude-standard", "-z", "--", "."];
            list.extend(excludes.iter().map(String::as_str));
            for f in nul_list(&self.run_bytes(&top, &list, &[0])?) {
                if capped || out.len() >= max {
                    capped = true;
                    break;
                }
                // 読めないもの（リンクのフォルダの下・大きすぎる）は飛ばす。入れ子のリポジトリは空になる
                if let Ok(d) = self.file_diff(&top, from, &f, true, &DiffOptions::default()) {
                    out.extend_from_slice(d.as_bytes());
                }
            }
        }
        Ok((String::from_utf8_lossy(&out).into_owned(), capped))
    }

    fn finish(&self, dir: &Path, op: Operation, abort: bool) -> Result<(), String> {
        let dir = self.check_top(dir)?;
        self.run(&dir, &[op.git_name(), if abort { "--abort" } else { "--continue" }]).map(drop)
    }
}

/// `-z` で区切った名前の並び
fn nul_list(out: &[u8]) -> Vec<String> {
    out.split(|b| *b == 0).filter(|f| !f.is_empty()).map(|f| String::from_utf8_lossy(f).into_owned()).collect()
}

/// 消したファイルの場所に、同じ名前のフォルダができているか（サブモジュールは除く。中身はフォルダでも、更新として扱う）
fn file_became_folder(dir: &Path, rel: &str) -> bool {
    let p = dir.join(rel);
    p.is_dir() && !p.is_symlink() && !p.join(".git").exists()
}

/// `rel` の下（自身を含む）の空のフォルダを `rel/` の形で集める。リンクと入れ子のリポジトリ（`.git` を持つ）には入らない。
/// shortcut: たどる項目は全部で 2000 まで（大きな未追加・無視のフォルダで止まらないように）。超えた先の空のフォルダは出ない
fn empty_dirs(top: &Path, rel: &str, out: &mut Vec<String>, seen: &mut usize) {
    let path = top.join(rel);
    let Ok(entries) = std::fs::read_dir(&path) else { return };
    let entries: Vec<_> = entries.flatten().collect();
    *seen += entries.len();
    if entries.is_empty() {
        out.push(format!("{rel}/"));
        return;
    }
    if *seen > 2000 || entries.iter().any(|e| e.file_name() == ".git") {
        return;
    }
    for e in entries {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            empty_dirs(top, &format!("{rel}/{}", e.file_name().to_string_lossy()), out, seen);
        }
    }
}
