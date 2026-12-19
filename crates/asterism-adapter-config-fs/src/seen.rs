use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    sync::Mutex,
};

/// ファイルごとに最後に見た内容のハッシュ。自分の書き込みと、内容の変わらない通知を無視するために使う。
#[derive(Default)]
pub struct SeenContents(Mutex<HashMap<PathBuf, u64>>);

impl SeenContents {
    /// 内容を記録し、前回から変わっていれば true。
    pub fn update(&self, path: &Path, content: &str) -> bool {
        let mut h = DefaultHasher::new();
        content.hash(&mut h);
        let hash = h.finish();
        let mut map = self.0.lock().expect("lock");
        map.insert(path.to_path_buf(), hash) != Some(hash)
    }
}
