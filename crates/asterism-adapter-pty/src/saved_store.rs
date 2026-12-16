//! ターミナルの残した出力を `<dir>/<タスク>/<パネル>.json` に置く（自分だけが読める 0600。出力には秘密が出ることがあるため）。

use std::{
    fs::OpenOptions,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

use asterism_terminal::saved::{Saved, SavedStore};

pub struct FileSavedStore {
    dir: PathBuf,
}

impl FileSavedStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn task_dir(&self, task: &str) -> PathBuf {
        self.dir.join(encode(task))
    }

    fn file(&self, task: &str, panel: &str) -> PathBuf {
        self.task_dir(task).join(format!("{}.json", encode(panel)))
    }
}

/// タスクの ID（`web-app/fix-login`）とパネルの ID を、1 つのファイル名にする（`/` と `%` を逃がす）。
/// 空・`.`・`..` が保存先そのものや親を指さないよう、空は `%`、頭の `.` は `%2E` にする（`%` は逃がしてあるので重ならない）
fn encode(s: &str) -> String {
    let e = s.replace('%', "%25").replace('/', "%2F");
    if e.is_empty() {
        "%".into()
    } else if let Some(rest) = e.strip_prefix('.') {
        format!("%2E{rest}")
    } else {
        e
    }
}

fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    let mut f = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
    f.write_all(text.as_bytes())?;
    std::fs::rename(tmp, path)
}

impl SavedStore for FileSavedStore {
    fn save(&self, task: &str, panel: &str, saved: &Saved) {
        let path = self.file(task, panel);
        let result = std::fs::create_dir_all(self.task_dir(task))
            .and_then(|_| write_private(&path, &serde_json::to_string(saved).unwrap_or_default()));
        if let Err(e) = result {
            eprintln!("asterism: ターミナルの出力を残せません（{}）: {e}", path.display());
        }
    }

    fn get(&self, task: &str, panel: &str) -> Option<Saved> {
        serde_json::from_str(&std::fs::read_to_string(self.file(task, panel)).ok()?).ok()
    }

    fn remove(&self, task: &str, panel: &str) {
        let _ = std::fs::remove_file(self.file(task, panel));
    }

    fn remove_task(&self, task: &str) {
        let _ = std::fs::remove_dir_all(self.task_dir(task));
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn odd_ids_stay_inside_the_folder_and_removing_one_task_keeps_the_others() {
        assert_eq!(super::encode(""), "%");
        assert_eq!(super::encode("."), "%2E");
        assert_eq!(super::encode(".."), "%2E.");
        assert_eq!(super::encode("web/fix"), "web%2Ffix");
        let t = tempfile::tempdir().unwrap();
        let store = super::FileSavedStore::new(t.path().join("terminals"));
        let saved = Saved { text: "x".into(), agent: None, hibernated: false };
        store.save("web/a", "p", &saved);
        for odd in ["", ".", ".."] {
            store.remove_task(odd);
        }
        assert!(store.get("web/a", "p").is_some(), "ほかのタスクの出力は消えない");
        assert!(t.path().join("terminals").is_dir());
    }

    use asterism_terminal::saved::{AgentSession, Saved, SavedStore};

    use super::FileSavedStore;

    #[test]
    fn saves_privately_reads_back_and_removes() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileSavedStore::new(dir.path().join("terminals"));
        let saved = Saved {
            text: "out".into(),
            agent: Some(AgentSession { agent: "claude".into(), id: Some("s".into()) }),
            hibernated: true,
        };
        store.save("web/a", "terminal-2", &saved);
        store.save("web/a", "terminal", &saved);
        assert_eq!(store.get("web/a", "terminal-2"), Some(saved));
        let file = dir.path().join("terminals/web%2Fa/terminal-2.json");
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        store.remove("web/a", "terminal-2");
        assert!(store.get("web/a", "terminal-2").is_none());
        store.remove_task("web/a");
        assert!(store.get("web/a", "terminal").is_none());
        assert!(store.get("web/b", "x").is_none());
    }
}
