//! ワークツリーの責務の入口: git の port・記録の保存先・記録をまとめ、コマンドと「対応済みにしたときの片付け」を受ける。

use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use asterism_kernel::{
    error::{CommandError, ErrorCode},
    event::{Cleanup, Event},
    id::TaskId,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    commands,
    git::Git,
    git::WorktreeStatus,
    records::{RecordStore, Records, WorktreeRecord},
};

/// `worktree.attach` の引数。タスクにワークツリーを関連付けて記録します（対応済みにしたときのクリーンアップに使います）。タスクを追加した後に画面が呼びます。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct AttachArgs {
    task: String,
    repo_root: String,
    path: String,
    branch: String,
    /// ベースブランチ（`worktree.create` が返した ref の名前か HEAD のコミット）。差分を取るときのベースになります
    #[serde(default)]
    base: Option<String>,
}

/// `worktree.get` の引数。タスクに関連付けたワークツリーを返します（無ければ null）。
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct GetArgs {
    task: String,
}

pub struct Worktrees {
    git: Arc<dyn Git>,
    store: Mutex<Box<dyn RecordStore>>,
    records: Mutex<Records>,
}

impl Worktrees {
    /// 保存先から記録を読む。読めなければエラー（消さない）。
    pub fn open(git: Arc<dyn Git>, store: Box<dyn RecordStore>) -> Result<Self, String> {
        let records = store.load()?;
        Ok(Self { git, store: Mutex::new(store), records: Mutex::new(records) })
    }

    /// `run` と同じ。加えて、関連付けが変わったタスクを `WorktreeChanged` で返す（core が画面に配る）
    pub fn run_with_events(&self, id: &str, args: Value) -> Result<(Value, Vec<Event>), CommandError> {
        if id != "worktree.attach" {
            return Ok((self.run(id, args)?, vec![]));
        }
        let changed = self.attach(args)?;
        Ok((Value::Null, changed.into_iter().map(|t| Event::WorktreeChanged { task: TaskId(t) }).collect()))
    }

    /// 関連付けて、関連付けが変わったタスク（このタスクと、記録を外したタスク）を返す
    fn attach(&self, args: Value) -> Result<Vec<String>, CommandError> {
        let a: AttachArgs = serde_json::from_value(args).map_err(|e| invalid(e.to_string()))?;
        for p in [&a.repo_root, &a.path] {
            if !Path::new(p).is_absolute() {
                return Err(invalid(format!("絶対パスで指定してください: {p}")));
            }
        }
        let record = WorktreeRecord { repo_root: a.repo_root, path: a.path, branch: a.branch, base: a.base };
        // 同じ場所を前に使っていたタスクの記録は外す（その場所の持ち主は、最後に結び付けたこのタスク。
        // 前のタスクから、使い直したこのタスクのワークツリーを消したり片付けたりさせない）。
        // 同じリポジトリの同じ名前のブランチの記録も外す（作り直せたのは前のブランチが消えたから。持ち主はこのタスク）
        let mut changed: Vec<String> = self
            .records
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|(t, r)| {
                (self.same(&r.path, &record.path)
                    || (r.branch == record.branch && self.same(&r.repo_root, &record.repo_root)))
                    && **t != a.task
            })
            .map(|(t, _)| t.clone())
            .collect();
        for t in &changed {
            self.store.lock().unwrap_or_else(|e| e.into_inner()).put(t, None).map_err(failed)?;
            self.records.lock().unwrap_or_else(|e| e.into_inner()).remove(t);
        }
        // 保存してからメモリを変える（保存に失敗したら覚えない）
        self.store.lock().unwrap_or_else(|e| e.into_inner()).put(&a.task, Some(&record)).map_err(failed)?;
        self.records.lock().unwrap_or_else(|e| e.into_inner()).insert(a.task.clone(), record);
        changed.push(a.task);
        Ok(changed)
    }

    pub fn run(&self, id: &str, args: Value) -> Result<Value, CommandError> {
        match id {
            "worktree.attach" => self.attach(args).map(|_| Value::Null),
            "worktree.get" => {
                let a: GetArgs = serde_json::from_value(args).map_err(|e| invalid(e.to_string()))?;
                // ロックを離してから持ち主を確かめる（taken_by_other もロックを取る）
                let record = self.records.lock().unwrap_or_else(|e| e.into_inner()).get(&a.task).cloned();
                // 画面の差分・ソース管理・ファイル操作・ターミナルはこの場所を使うので、ほかのタスクも同じ場所を記録していたら渡さない
                // （記録が外れる前の版で、同じ場所を別の書き方で結び付けた記録が残っていることがある。記録は書き換えない）
                if let Some(r) = &record
                    && self.taken_by_other(Some(&a.task), &r.path, None)
                {
                    return Err(failed(format!(
                        "{} は別のタスクも関連付けているため、使用しません。どちらかのタスクを削除するか、使うタスクで worktree.attach をやり直して関連付けてください",
                        r.path
                    )));
                }
                // 消えた・別のリポジトリが同じ場所に置き直した場所は、画面が使わない（exists: false。別のプロジェクトのファイルを触らない）
                Ok(record.map_or(Value::Null, |r| {
                    let exists = self.git.is_worktree_of(Path::new(&r.repo_root), Path::new(&r.path));
                    let mut v = json!(r);
                    v["exists"] = json!(exists);
                    v
                }))
            }
            "worktree.status" => {
                let (task, root, path, branch) = (
                    args["task"].as_str().map(String::from),
                    args["repoRoot"].as_str().map(String::from),
                    args["path"].as_str().map(String::from),
                    args["branch"].as_str().map(String::from),
                );
                let mut status: WorktreeStatus = serde_json::from_value(commands::run(self.git.as_ref(), id, args)?)
                    .map_err(|e| failed(e.to_string()))?;
                if let (Some(path), Some(branch)) = (path, branch.as_deref())
                    && self.taken_by_other(task.as_deref(), &path, Some(branch))
                {
                    status = WorktreeStatus {
                        branch_exists: status.branch_exists,
                        unpushed: status.unpushed,
                        taken: true,
                        ..Default::default()
                    };
                }
                // 同じ名前のブランチを別のタスクが作り直していたら、それも無いものとして見せる（消す選択肢を出さない）
                if let (Some(task), Some(root), Some(branch)) = (task, root, branch)
                    && self.branch_taken(&task, &root, &branch)
                {
                    status = WorktreeStatus { branch_exists: false, unpushed: 0, ..status };
                }
                Ok(json!(status))
            }
            "worktree.remove" | "worktree.teardown" => {
                // 同じ場所を別のタスクが使い直していたら、そちらのワークツリーを消さない・そこで流さない
                if let Some(path) = args["path"].as_str()
                    && self.taken_by_other(args["task"].as_str(), path, args["branch"].as_str())
                {
                    return Err(failed(format!("{path} は別のタスクのワークツリーになっているため、操作しません")));
                }
                commands::run(self.git.as_ref(), id, args)
            }
            "worktree.deleteBranch" => {
                if let (Some(task), Some(root), Some(branch)) =
                    (args["task"].as_str(), args["repoRoot"].as_str(), args["branch"].as_str())
                    && self.branch_taken(task, root, branch)
                {
                    return Err(failed(format!("ブランチ {branch} は別のタスクが使用しているため、削除しません")));
                }
                commands::run(self.git.as_ref(), id, args)
            }
            _ => commands::run(self.git.as_ref(), id, args),
        }
    }

    /// その場所のワークツリーが、このタスクではなく別のタスクのものか（場所の持ち主は最後に結び付けたタスク）。
    /// タスクの ID を渡されたら、その場所を別のタスクが結び付けた記録があるかで決める（同じブランチ名で作り直されても見分ける）。
    /// 記録の無いタスク（結び付ける前の版で作ったもの）も、ほかのタスクの記録が無い場所なら自分のものとして扱える。
    /// ID が無い呼び出し（CLI・作りかけのタスクの巻き戻し）は、同じ場所を別のブランチで結び付けた記録があるかで決める
    /// （今いるブランチでは決めない: 中でブランチを切り替えても持ち主は変わらない）
    fn taken_by_other(&self, task: Option<&str>, path: &str, branch: Option<&str>) -> bool {
        self.records.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|(t, r)| {
            task.map_or(branch.is_some_and(|b| r.branch != b), |task| t != task) && self.same(&r.path, path)
        })
    }

    /// 記録のパスと渡されたパスが同じ場所か。保存した記録は書き換えずに、比べるときに両方を実体にする
    /// （/tmp と /private/tmp など、別の書き方で同じ場所を結び付けられても持ち主を見分ける）
    fn same(&self, a: &str, b: &str) -> bool {
        self.git.same_place(Path::new(a), Path::new(b))
    }

    /// 同じリポジトリの同じ名前のブランチを、別のタスクが結び付けているか（片付けた後に、別のタスクが同じ名前で作り直した）
    fn branch_taken(&self, task: &str, root: &str, branch: &str) -> bool {
        self.records
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .any(|(t, r)| t != task && r.branch == branch && self.same(&r.repo_root, root))
    }

    /// タスクを消したとき（`TaskRemoved` の受け手）、そのタスクとワークツリーの結び付きを忘れる。ワークツリーとブランチは消さない
    /// （同じ名前のタスクを作り直すと同じ ID になるので、古い結び付きを引き継がせない）。
    pub fn forget(&self, task: &str) -> Result<(), String> {
        self.store.lock().unwrap_or_else(|e| e.into_inner()).put(task, None)?;
        self.records.lock().unwrap_or_else(|e| e.into_inner()).remove(task);
        Ok(())
    }

    /// タスクを対応済みにしたときの片付け（`TaskMarkedDone` の受け手）。記録が無い・もう消えているものは何もしない
    /// （画面は確認を取ってから自分で消し、その後で対応済みにするので、そのときはここでは何も残っていない）。
    /// 失われる変更があるものは消さない: コミットしていない変更のあるワークツリー、このブランチにしかないコミットのあるブランチ。
    pub fn cleanup(&self, task: &str, cleanup: Cleanup) -> Result<(), String> {
        if cleanup == Cleanup::None {
            return Ok(());
        }
        let Some(rec) = self.records.lock().unwrap_or_else(|e| e.into_inner()).get(task).cloned() else {
            return Ok(());
        };
        let (root, path) = (Path::new(&rec.repo_root), Path::new(&rec.path));
        let status = self.git.status(root, Some(path), &rec.branch)?;
        // 同じ場所を別のタスクが使い直していたら、そちらは片付けない
        if self.taken_by_other(Some(task), &rec.path, Some(&rec.branch)) {
            return Ok(());
        }
        if status.worktree_exists {
            self.git.remove_worktree(root, path, false, false)?;
        }
        if cleanup == Cleanup::WorktreeAndBranch
            && status.branch_exists
            && !self.branch_taken(task, &rec.repo_root, &rec.branch)
        {
            if status.unpushed > 0 {
                return Err(format!(
                    "{} にしかないコミットが {} 件あるため、ブランチは削除しません",
                    rec.branch, status.unpushed
                ));
            }
            // 失われるコミットは無いので、マージの判定（-d）に任せず消す
            self.git.delete_branch(root, &rec.branch, true)?;
        }
        Ok(())
    }
}

fn invalid(message: String) -> CommandError {
    CommandError::new(ErrorCode::InvalidArgs, message)
}

fn failed(message: String) -> CommandError {
    CommandError::new(ErrorCode::Failed, message)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::{
        git::{Base, Setup, SetupReport, WorktreeStatus},
        records::MemoryRecordStore,
    };

    struct FakeGit {
        status: WorktreeStatus,
        calls: Mutex<Vec<String>>,
    }

    impl Git for FakeGit {
        fn add_worktree(&self, _: &Path, _: &Path, _: &str, _: &str) -> Result<Base, String> {
            Ok(Base::Head { commit: "c0ffee".into() })
        }
        fn status(&self, _: &Path, _: Option<&Path>, _: &str) -> Result<WorktreeStatus, String> {
            Ok(self.status.clone())
        }
        fn remove_worktree(&self, _: &Path, p: &Path, force: bool, _: bool) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("remove {} {force}", p.display()));
            Ok(())
        }
        fn delete_branch(&self, _: &Path, b: &str, force: bool) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("branch {b} {force}"));
            Ok(())
        }
        fn setup(&self, _: &Path, _: &Path, _: &Setup) -> SetupReport {
            SetupReport::default()
        }
        /// macOS の /private/tmp と /tmp のように、/private の下を同じ場所とみなす（末尾の / は Path の比べ方で同じになる）
        fn same_place(&self, a: &Path, b: &Path) -> bool {
            let real = |p: &Path| Path::new("/").join(p.strip_prefix("/private").unwrap_or(p));
            real(a) == real(b)
        }
        fn is_worktree_of(&self, _: &Path, _: &Path) -> bool {
            self.status.worktree_exists
        }
    }

    fn service(status: WorktreeStatus) -> (Worktrees, Arc<FakeGit>) {
        let git = Arc::new(FakeGit { status, calls: Mutex::default() });
        let w = Worktrees::open(git.clone(), Box::new(MemoryRecordStore)).unwrap();
        w.run("worktree.attach", json!({ "task": "web/a", "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a" }))
            .unwrap();
        (w, git)
    }

    fn live() -> WorktreeStatus {
        WorktreeStatus { worktree_exists: true, branch_exists: true, ..Default::default() }
    }

    #[test]
    fn cleanup_follows_the_choice_and_skips_what_is_gone() {
        let (w, git) = service(live());
        w.cleanup("web/a", Cleanup::None).unwrap();
        w.cleanup("web/unknown", Cleanup::WorktreeAndBranch).unwrap();
        assert!(git.calls.lock().unwrap().is_empty());
        w.cleanup("web/a", Cleanup::WorktreeAndBranch).unwrap();
        assert_eq!(*git.calls.lock().unwrap(), ["remove /w/a false", "branch asterism/a true"]);

        let (w, git) = service(WorktreeStatus::default());
        w.cleanup("web/a", Cleanup::WorktreeAndBranch).unwrap();
        assert!(git.calls.lock().unwrap().is_empty(), "画面が先に消したものは触らない");
    }

    #[test]
    fn get_says_whether_the_recorded_place_is_still_a_worktree_of_the_repo() {
        let (w, _) = service(live());
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap()["exists"], true);
        let (w, _) = service(WorktreeStatus::default());
        let got = w.run("worktree.get", json!({ "task": "web/a" })).unwrap();
        assert_eq!((got["path"].as_str(), got["exists"].as_bool()), (Some("/w/a"), Some(false)));
    }

    #[test]
    fn forgetting_a_task_drops_its_worktree_without_touching_git() {
        let (w, git) = service(live());
        w.forget("web/a").unwrap();
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap(), Value::Null);
        w.cleanup("web/a", Cleanup::WorktreeAndBranch).unwrap();
        assert!(git.calls.lock().unwrap().is_empty(), "忘れたワークツリーは片付けの対象にならない");
    }

    #[test]
    fn a_place_taken_over_by_another_task_is_not_this_tasks_worktree() {
        // 同じ場所を、別のタスク（web/b、ブランチ asterism/b）が使い直していて、中で別のブランチに切り替えている
        let (w, git) = service(WorktreeStatus { head: Some("feature/y".into()), ..live() });
        w.run("worktree.attach", json!({ "task": "web/b", "repoRoot": "/r", "path": "/w/a", "branch": "asterism/b" }))
            .unwrap();
        let s = w.run("worktree.status", json!({ "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a" })).unwrap();
        assert_eq!(s["worktreeExists"], false, "前のタスクからは無いものとして見える");
        assert_eq!(s["taken"], true, "別のタスクが持っていると分かる");
        let s = w.run("worktree.status", json!({ "repoRoot": "/r", "path": "/w/a", "branch": "asterism/b" })).unwrap();
        assert_eq!(s["worktreeExists"], true);
        let remove = json!({ "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a", "force": true });
        assert!(w.run("worktree.remove", remove).is_err(), "前のタスクからは消さない");
        w.cleanup("web/a", Cleanup::WorktreeAndBranch).unwrap();
        assert!(git.calls.lock().unwrap().is_empty(), "前のタスクの片付けでも消さない（前のタスクの記録は外れている）");
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap(), Value::Null);

        // 自分のワークツリーの中でブランチを切り替えただけ（その名前の記録は無い）なら、自分のもの
        let (w, _) = service(WorktreeStatus { head: Some("feature/x".into()), ..live() });
        let s = w.run("worktree.status", json!({ "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a" })).unwrap();
        assert_eq!(s["worktreeExists"], true);
    }

    #[test]
    fn a_place_and_branch_reused_by_another_task_is_judged_by_task_id() {
        // web/a を片付けた後、web/b が同じ場所に同じ名前のブランチで作り直した
        let (w, git) = service(live());
        w.run("worktree.attach", json!({ "task": "web/b", "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a" }))
            .unwrap();
        let of = |task: &str| json!({ "task": task, "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a" });
        let s = w.run("worktree.status", of("web/a")).unwrap();
        assert_eq!(
            (s["worktreeExists"].clone(), s["branchExists"].clone(), s["taken"].clone()),
            (json!(false), json!(false), json!(true))
        );
        assert_eq!(w.run("worktree.status", of("web/b")).unwrap()["worktreeExists"], true);
        let with = |task: &str, extra: Value| {
            let mut v = of(task);
            v.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            v
        };
        assert!(
            w.run("worktree.remove", with("web/a", json!({ "force": true }))).is_err(),
            "web/b のワークツリーを消さない"
        );
        assert!(w.run("worktree.teardown", with("web/a", json!({ "commands": ["make stop"] }))).is_err());
        let no_branch = json!({ "task": "web/a", "repoRoot": "/r", "path": "/w/a" });
        assert!(w.run("worktree.remove", no_branch).is_err(), "ブランチを渡さなくても、タスクの ID で断る");
        let branch = json!({ "task": "web/a", "repoRoot": "/r", "branch": "asterism/a", "force": true });
        assert!(w.run("worktree.deleteBranch", branch).is_err(), "web/b のブランチを消さない");
        assert!(git.calls.lock().unwrap().is_empty());
        w.run("worktree.remove", with("web/b", json!({}))).unwrap();
        assert_eq!(*git.calls.lock().unwrap(), ["remove /w/a false"]);

        // 同じ名前のブランチを別の場所で作り直したときも、ブランチの持ち主は後のタスク
        let (w, _) = service(live());
        w.run("worktree.attach", json!({ "task": "web/b", "repoRoot": "/r", "path": "/w/b", "branch": "asterism/a" }))
            .unwrap();
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap(), Value::Null);
        let b = json!({ "task": "web/b", "repoRoot": "/r", "path": "/w/b", "branch": "asterism/a" });
        assert_eq!(w.run("worktree.status", b).unwrap()["branchExists"], true);
        let a = json!({ "task": "web/a", "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a" });
        assert_eq!(w.run("worktree.status", a).unwrap()["branchExists"], false);

        // 記録の無いタスク（結び付ける前の版で作ったもの）は、ほかのタスクの記録が無い場所なら今までどおり扱える
        let (w, git) = service(live());
        let old = json!({ "task": "web/old", "repoRoot": "/r", "path": "/w/old", "branch": "asterism/old" });
        assert_eq!(w.run("worktree.status", old.clone()).unwrap()["worktreeExists"], true);
        w.run("worktree.remove", old).unwrap();
        // 記録の無いタスクでも、ほかのタスクが結び付けた場所は断る
        let old = json!({ "task": "web/old", "repoRoot": "/r", "path": "/w/a", "branch": "asterism/a" });
        assert!(w.run("worktree.remove", old).is_err());
        assert_eq!(*git.calls.lock().unwrap(), ["remove /w/old false"]);
    }

    #[test]
    fn the_same_place_written_another_way_is_judged_by_its_real_path() {
        // web/b が、web/a の場所（/w/a）とリポジトリ（/r）を別の書き方で結び付けた
        let (w, git) = service(live());
        w.run(
            "worktree.attach",
            json!({ "task": "web/b", "repoRoot": "/private/r/", "path": "/private/w/a/", "branch": "asterism/a" }),
        )
        .unwrap();
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap(), Value::Null, "前のタスクの記録は外す");
        let of =
            |task: &str, path: &str| json!({ "task": task, "repoRoot": "/r", "path": path, "branch": "asterism/a" });
        assert_eq!(w.run("worktree.status", of("web/a", "/w/a")).unwrap()["taken"], true);
        assert!(w.run("worktree.remove", of("web/a", "/w/a")).is_err(), "web/b のワークツリーを消さない");
        assert!(w.run("worktree.deleteBranch", of("web/a", "/w/a")).is_err(), "web/b のブランチを消さない");
        assert!(git.calls.lock().unwrap().is_empty());
        w.run("worktree.remove", of("web/b", "/w/a")).unwrap();
        assert_eq!(*git.calls.lock().unwrap(), ["remove /w/a false"], "持ち主は別の書き方でも操作できる");

        // 記録が外れる前の版で、同じ場所を別の書き方で結び付けた 2 件が残っていても、別のタスクのものとして断る
        let (w, git) = service(live());
        w.records.lock().unwrap().insert(
            "web/b".into(),
            WorktreeRecord {
                repo_root: "/r".into(),
                path: "/private/w/a".into(),
                branch: "asterism/b".into(),
                base: None,
            },
        );
        assert!(w.run("worktree.remove", of("web/a", "/w/a")).is_err());
        w.cleanup("web/a", Cleanup::WorktreeAndBranch).unwrap();
        assert!(git.calls.lock().unwrap().is_empty(), "片付けでも消さない");
    }

    #[test]
    fn a_place_recorded_by_two_tasks_is_refused_until_one_lets_go() {
        // 記録が外れる前の版で、同じ場所を別の書き方で 2 つのタスクが結び付けた記録が残っている
        let dup = || {
            let (w, _) = service(live());
            w.records.lock().unwrap().insert(
                "web/b".into(),
                WorktreeRecord {
                    repo_root: "/r".into(),
                    path: "/private/w/a".into(),
                    branch: "asterism/b".into(),
                    base: None,
                },
            );
            w
        };
        let w = dup();
        for t in ["web/a", "web/b"] {
            let err = w.run("worktree.get", json!({ "task": t })).unwrap_err();
            assert!(err.message.contains("worktree.attach"), "抜け出し方を伝える: {}", err.message);
        }
        // 片方のタスクを消すと、残ったタスクから使える
        w.forget("web/b").unwrap();
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap()["path"], "/w/a");
        // 結び付け直すと、そのタスクが持ち主になり、もう片方の記録は外れる
        let w = dup();
        w.run("worktree.attach", json!({ "task": "web/b", "repoRoot": "/r", "path": "/w/a", "branch": "asterism/b" }))
            .unwrap();
        assert_eq!(w.run("worktree.get", json!({ "task": "web/b" })).unwrap()["path"], "/w/a");
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap(), Value::Null);
    }

    #[test]
    fn cleanup_keeps_a_branch_with_commits_only_on_it() {
        let (w, git) = service(WorktreeStatus { unpushed: 2, ..live() });
        let err = w.cleanup("web/a", Cleanup::WorktreeAndBranch).unwrap_err();
        assert!(err.contains("2 件"), "{err}");
        assert_eq!(*git.calls.lock().unwrap(), ["remove /w/a false"], "ワークツリーは消し、ブランチは残す");
        assert_eq!(w.run("worktree.get", json!({ "task": "web/a" })).unwrap()["branch"], "asterism/a");
        assert_eq!(w.run("worktree.get", json!({ "task": "web/x" })).unwrap(), Value::Null);
        assert_eq!(
            w.run("worktree.attach", json!({ "task": "t", "repoRoot": "r", "path": "/p", "branch": "b" }))
                .unwrap_err()
                .code,
            ErrorCode::InvalidArgs
        );
    }
}
