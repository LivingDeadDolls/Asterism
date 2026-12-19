//! `asterism_worktree::git::Git` の実装（ワークツリーとブランチ）。

use std::path::Path;

use asterism_worktree::git::{Base, Git, Setup, SetupReport, WorktreeStatus};

use crate::{cli::GitCli, exclude, setup::run_setup};

impl Git for GitCli {
    fn add_worktree(&self, root: &Path, path: &Path, branch: &str, base: &str) -> Result<Base, String> {
        let root = self.check_top(root)?;
        if path.exists() {
            return Err(format!("{} はすでに存在します", path.display()));
        }
        // フォルダを手で消したワークツリーの登録が残っていると、同じ場所に作れない（missing but already registered）
        self.forget_missing(&root, |p, _| same_place(p, path));
        let path_s = path.to_string_lossy();
        // 分岐元: 指定の ref → 今の HEAD → コミットが無ければ空のブランチ（--orphan）
        let resolved = if self.has_commit(&root, base) {
            Base::Ref { name: base.to_string() }
        } else if self.has_commit(&root, "HEAD") {
            Base::Head { commit: self.run(&root, &["rev-parse", "HEAD"])? }
        } else {
            Base::Orphan
        };
        let args: Vec<&str> = match &resolved {
            // リモートの ref から作っても upstream にしない（素の git push が分岐元の main へ向かわないように）
            Base::Ref { name } => vec!["worktree", "add", "--no-track", "-b", branch, &path_s, name],
            Base::Head { commit } => vec!["worktree", "add", "-b", branch, &path_s, commit],
            Base::Orphan => vec!["worktree", "add", "--orphan", "-b", branch, &path_s],
        };
        self.run(&root, &args).map_err(|e| match resolved {
            // --orphan は git 2.42 から
            Base::Orphan => {
                format!("{e}（コミットが 1 つも無いリポジトリでは空のブランチを作成します。git 2.42 以降が必要です）")
            }
            _ => e,
        })?;
        Ok(resolved)
    }

    fn status(&self, root: &Path, path: Option<&Path>, branch: &str) -> Result<WorktreeStatus, String> {
        let root = self.check_top(root)?;
        let head = format!("refs/heads/{branch}");
        let branch_exists = self.has_commit(&root, &head);
        // 中でブランチを切り替えても、このタスクのワークツリーのまま（同じ場所を別のタスクが使い直したかは、
        // core が記録と今いるブランチ（head）を照らして見分ける）
        // 別のリポジトリが同じ場所・同じブランチ名で置いたものも、このタスクのものとはみなさない（共有の .git の実体で比べる）
        let common = |dir: &Path| {
            self.run(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"])
                .ok()
                .and_then(|d| Path::new(&d).canonicalize().ok())
        };
        let root_common = common(&root);
        let worktree = path.filter(|p| self.check_top(p).is_ok() && root_common.is_some() && common(p) == root_common);
        // 今いるブランチ（--short は同じ名前のタグがあると heads/<名前> を返すので、完全な名前から外す）
        let current = worktree
            .and_then(|p| self.run(p, &["symbolic-ref", "-q", "HEAD"]).ok())
            .and_then(|r| r.strip_prefix("refs/heads/").map(String::from));
        let uncommitted = match worktree {
            // 未追跡のファイルは、利用者の設定（status.showUntrackedFiles=no）に関わらず数える（消すと失われるため。
            // -c はサブモジュールの中の status にも届く）
            Some(p) => self
                .run(p, &["-c", "status.showUntrackedFiles=all", "status", "--porcelain", "--untracked-files=all"])?
                .lines()
                .filter(|l| !l.is_empty())
                .count(),
            None => 0,
        };
        // このブランチにしかないコミット（ほかのローカルブランチにもリモートにも無いもの）。ブランチを消すと失われる数
        let unpushed = if branch_exists {
            // --branches に付ける --exclude は refs/heads/ を除いた名前で書く（git rev-list の決まり）
            let exclude = format!("--exclude={branch}");
            let count =
                self.run(&root, &["rev-list", "--count", &head, "--not", &exclude, "--branches", "--remotes"])?;
            count.parse().map_err(|_| format!("git rev-list の出力を読み取れません: {count}"))?
        } else {
            0
        };
        Ok(WorktreeStatus {
            uncommitted,
            unpushed,
            worktree_exists: worktree.is_some(),
            branch_exists,
            head: current,
            taken: false,
        })
    }

    fn remove_worktree(&self, root: &Path, path: &Path, force: bool) -> Result<(), String> {
        let root = self.check_top(root)?;
        // detached HEAD で作ったコミット（どのブランチにもリモートにも無いもの）は、ワークツリーを消すと辿れなくなるので、force でも消さない。
        // HEAD がまだ無い（コミットの無い空のブランチ）ときだけ 0 とみなす。それ以外で数えられなければ消さない
        // （末尾の -- は、HEAD という名前のファイルがあっても ref として読ませるため）
        if self.check_top(path).is_ok() && self.has_commit(path, "HEAD") {
            let n = self
                .run(path, &["rev-list", "--count", "HEAD", "--not", "--branches", "--remotes", "--"])
                .map_err(|e| {
                    format!("どのブランチにも無いコミットがあるかを確認できないため、ワークツリーを削除しません: {e}")
                })?;
            if n.trim() != "0" {
                return Err(format!(
                    "どのブランチにも無いコミットが {} 件あるため、ワークツリーを削除しません。git branch <名前> で残してから削除してください",
                    n.trim()
                ));
            }
        }
        let path_s = path.to_string_lossy();
        // force でなければ、変更が無いことを git と同じ見方（サブモジュールの中も見る）で先に確かめる。未追跡のファイルは
        // 利用者の設定（status.showUntrackedFiles=no）に関わらず見る。--force は、変更が無いと確かめたうえで、
        // サブモジュールを初期化したワークツリーのときだけ付ける（git はそれを、変更が無くても --force なしでは消さないため）。
        // 確かめられない（ワークツリーの一番上として読めない）ときは --force を付けず、git 自身の確かめに任せる
        let mut force_arg = force;
        if !force && self.check_top(path).is_ok() {
            let changes = self.run(
                path,
                &[
                    "-c",
                    "status.showUntrackedFiles=all",
                    "status",
                    "--porcelain",
                    "--untracked-files=all",
                    "--ignore-submodules=none",
                ],
            )?;
            if !changes.trim().is_empty() {
                return Err(format!(
                    "{path_s} にコミットしていない変更・新しいファイルがあるため、ワークツリーを削除しません"
                ));
            }
            // 「-」で始まる行は初期化していないサブモジュール。読めなければ上げない（git が断る側に倒れる）
            force_arg = self
                .run(path, &["submodule", "status"])
                .is_ok_and(|out| out.lines().any(|l| !l.is_empty() && !l.starts_with('-')));
        }
        // git 自身の変更の確かめ（--force なしのとき）も、未追跡のファイルを見るようにする
        let mut args = vec!["-c", "status.showUntrackedFiles=all", "worktree", "remove"];
        if force_arg {
            args.push("--force");
        }
        args.push(&path_s);
        self.run(&root, &args)?;
        // 準備が info/exclude に足したこのワークツリーの区画を消す（本体のチェックアウトで同じ名前のファイルが隠れ続けないように。K65）
        if let Err(e) = self.edit_exclude(&root, |old| exclude::without_block(old, &path_s)) {
            eprintln!("asterism: info/exclude からワークツリー {path_s} の行を消せません: {e}");
        }
        Ok(())
    }

    fn delete_branch(&self, root: &Path, branch: &str, force: bool) -> Result<(), String> {
        let root = self.check_top(root)?;
        // フォルダを手で消したワークツリーの登録が残っていると、そのブランチを消せない
        self.forget_missing(&root, |_, b| b == Some(branch));
        self.run(&root, &["branch", if force { "-D" } else { "-d" }, branch]).map(drop)
    }

    fn setup(&self, root: &Path, path: &Path, setup: &Setup) -> SetupReport {
        // コピーとリンクしたものは、準備のコマンドより先に git に無視させる（「全部コミット」や、コマンドの中の git add -A で拾わないように。
        // `node_modules/` は symlink に当たらない）。無視させられなければコマンドは流さない
        run_setup(root, path, setup, |report| {
            let made: Vec<&String> = report.copied.iter().chain(&report.linked).collect();
            if made.is_empty() {
                return Ok(());
            }
            let ignored = self
                .exclude(path, &made)
                .map_err(|e| format!("コピー・リンクしたものを git の無視の対象にできません: {e}"))
                .and_then(|()| self.ensure_ignored(path, &made));
            // 無視させられた・確かめられたと言えないときは、置いたばかりの写しとリンクを全部取り除く（「全部コミット」に入らないように）
            if let Err(e) = ignored {
                // 足した無視の区画も外す（取り除いた名前を、本体やほかのワークツリーで隠し続けないように）
                let tag = path.to_string_lossy();
                let _ = self.edit_exclude(path, |old| exclude::without_block(old, &tag));
                let left: Vec<&str> = made
                    .iter()
                    .filter(|r| {
                        let p = path.join(r);
                        std::fs::remove_file(&p).is_err() && std::fs::symlink_metadata(&p).is_ok()
                    })
                    .map(|r| r.as_str())
                    .collect();
                return Err(if left.is_empty() {
                    format!("{e}（コピー・リンクしたものは削除しました）")
                } else {
                    format!("{e}（{} を削除できませんでした。コミットに含めないよう削除してください）", left.join("・"))
                });
            }
            Ok(())
        })
    }
}

impl GitCli {
    /// フォルダが無くなったのに登録が残っているワークツリー（`git worktree list` の prunable）のうち、`want`（場所・ブランチ）に
    /// 当たるものだけ登録を外す。git worktree prune は使わない（外したドライブの上など、ほかのワークツリーの登録まで消すため）。
    /// 失敗しても続ける（呼ぶ側の git が理由を出す）
    fn forget_missing(&self, root: &Path, want: impl Fn(&Path, Option<&str>) -> bool) {
        let Ok(list) = self.run(root, &["worktree", "list", "--porcelain"]) else { return };
        for block in list.split("\n\n") {
            let path = block.lines().find_map(|l| l.strip_prefix("worktree "));
            let branch = block.lines().find_map(|l| l.strip_prefix("branch refs/heads/"));
            let missing = block.lines().any(|l| l.starts_with("prunable"));
            if let Some(p) = path.filter(|p| missing && want(Path::new(p), branch) && !Path::new(p).exists()) {
                // フォルダが無いワークツリーの remove は、その登録だけを外す
                if let Err(e) = self.run(root, &["worktree", "remove", p]) {
                    eprintln!("asterism: フォルダの無いワークツリー {p} の登録を外せません: {e}");
                }
            }
        }
    }

    /// `rels` が git に無視されるかを確かめる（info/exclude に書いても、.gitignore の `!` の行が勝つと無視されない）。
    /// 無視されないものがあれば誤りにする（呼ぶ側が、置いたばかりの写し・リンクを取り除く）
    fn ensure_ignored(&self, worktree: &Path, rels: &[&String]) -> Result<(), String> {
        // 日本語の名前をそのまま出させる（`"` や改行を含む名前は引用されて一致しないが、そのときは無視されないとみなして取り除く側に倒れる）
        let mut args = vec!["-c", "core.quotePath=false", "check-ignore", "--"];
        args.extend(rels.iter().map(|r| r.as_str()));
        // 1 は「どれも無視されない」
        let out = self.run_bytes(worktree, &args, &[0, 1])?;
        let ignored: Vec<String> = String::from_utf8_lossy(&out).lines().map(String::from).collect();
        let shown: Vec<&String> = rels.iter().copied().filter(|r| !ignored.contains(r)).collect();
        if shown.is_empty() {
            return Ok(());
        }
        let names: Vec<&str> = shown.iter().map(|s| s.as_str()).collect();
        Err(format!("{} は .gitignore の `!` の行で無視されません", names.join("・")))
    }

    /// リポジトリの `info/exclude`（コミットしない、手元だけの無視の一覧。本体と全ワークツリーで 1 つ）の、このワークツリーの区画に書く。
    fn exclude(&self, worktree: &Path, rels: &[&String]) -> Result<(), String> {
        // 改行を含む名前は 1 行に書けない（書くと別の名前の無視の行になる）ので、書かずに断る
        if let Some(bad) = rels.iter().find(|r| r.contains(['\n', '\r'])) {
            return Err(format!("{bad:?} は名前に改行を含むため、無視の一覧に追加できません"));
        }
        let lines: Vec<String> = rels.iter().map(|r| exclude::literal_line(r)).collect();
        let tag = worktree.to_string_lossy().into_owned();
        self.edit_exclude(worktree, |old| exclude::with_block(old, &tag, &lines))
    }

    /// `info/exclude` を読んで書き換える（`dir` は本体かワークツリーのどれか。どこから聞いても同じファイル）。変わらなければ書かない。
    /// 読んでから書くまでは、同じリポジトリのほかの書き換え（別のタスクのワークツリーの作成・削除）と 1 つずつにし、一時ファイルから置き換える
    /// （同時に書いて、先に足した無視の行が消えると、コピーした .env などが「全部コミット」に入るため）。
    /// 読めないとき（無い以外）は書かない（利用者の無視の行を空から作り直して消さないように）。
    fn edit_exclude(&self, dir: &Path, change: impl Fn(&str) -> String) -> Result<(), String> {
        let file = self.run(dir, &["rev-parse", "--path-format=absolute", "--git-path", "info/exclude"])?;
        let file = Path::new(&file);
        let parent = file.parent().ok_or("info/exclude の場所が分かりません")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(parent.join(".asterism-exclude.lock"))
            .map_err(|e| e.to_string())?;
        lock.lock().map_err(|e| e.to_string())?;
        let old = match std::fs::read_to_string(file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{} を読み込めません: {e}", file.display())),
        };
        let new = change(&old);
        if new == old {
            return Ok(());
        }
        let tmp = parent.join(format!(".exclude.tmp-{}", std::process::id()));
        std::fs::write(&tmp, new).and_then(|()| std::fs::rename(&tmp, file)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })
    }
}

/// 同じ場所か（まだ無い場所もあるので、親のフォルダの実体で比べる。/tmp と /private/tmp など）
fn same_place(a: &Path, b: &Path) -> bool {
    let real = |p: &Path| p.parent().and_then(|d| d.canonicalize().ok()).zip(p.file_name()).map(|(d, n)| d.join(n));
    a == b || real(a).is_some_and(|x| real(b) == Some(x))
}
