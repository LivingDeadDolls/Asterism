use std::sync::{Arc, Mutex};

use asterism_adapter_config_fs::{paths::ConfigPaths, seen::SeenContents};
use asterism_core::core::Core;
use asterism_protocol::server::Server;
use notify::RecommendedWatcher;

pub struct AppState {
    pub paths: ConfigPaths,
    pub seen: Arc<SeenContents>,
    /// 状態の持ち主。画面（Tauri コマンド）と CLI（ソケット）の両方がここにつなぐ
    pub core: Arc<Core>,
    watcher: Mutex<Option<Arc<Mutex<RecommendedWatcher>>>>,
    /// CLI の口。持っている間だけ開いている（落とすとソケットのファイルを消す）
    socket: Mutex<Option<Server>>,
}

impl AppState {
    pub fn new(paths: ConfigPaths) -> Self {
        Self {
            core: Arc::new(open_core(&paths)),
            paths,
            seen: Arc::default(),
            watcher: Mutex::new(None),
            socket: Mutex::new(None),
        }
    }

    /// 監視はハンドルを持っている間だけ続くので、アプリが生きている間ここで持つ。
    pub fn keep_watcher(&self, watcher: Arc<Mutex<RecommendedWatcher>>) {
        *self.watcher.lock().expect("lock") = Some(watcher);
    }

    pub fn keep_socket(&self, server: Option<Server>) {
        *self.socket.lock().expect("lock") = server;
    }
}

/// タスクの状態を保存する DB のファイル名（ASTERISM_HOME の下。設定の監視は .toml だけを見るので、DB の変化では読み直さない）。
const STATE_DB: &str = "state.db";

/// DB を開けなければ、アプリは落とさずにメモリだけで続ける（終わると並びと対応済みは消える）。
// shortcut: 開けなかったことは標準エラーにだけ出す。画面への知らせ方は決めていない（docs/overnight-log.md の K25）
fn open_core(paths: &ConfigPaths) -> Core {
    let db = paths.home.join(STATE_DB);
    Core::open(&db).unwrap_or_else(|e| {
        eprintln!("asterism: タスクの状態を保存できないので、メモリだけで動きます: {e}");
        Core::new()
    })
}
