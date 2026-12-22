use std::{
    path::Path,
    sync::{Arc, Mutex, RwLock},
};

use asterism_adapter_acp::AcpRuntime;
use asterism_adapter_git::cli::GitCli;
use asterism_adapter_pty::NativePty;
use asterism_adapter_sqlite::{
    session_log::SqliteSessionLog, task_repository::SqliteTaskRepository, worktree_store::SqliteWorktreeStore,
};
use asterism_command::{
    registry::{Handler, RegisterError, Registry},
    when::Context,
};
use asterism_kernel::command::{CommandOutcome, CommandSpec};
use asterism_session::conversations::Conversations;
use asterism_session::log::{MemorySessionLog, SessionLog};
use asterism_task::persistent::PersistentBoard;
use asterism_terminal::terminals::Terminals;
use asterism_worktree::{git::Git, records::MemoryRecordStore, service::Worktrees};
use serde_json::{Value, json};

use crate::dispatch::{Dispatcher, Subscriber};

/// 組み立て役。責務の crate のコマンドを登録簿に載せ、出たイベントを配る。自分ではロジックを持たない。
pub struct Core {
    registry: RwLock<Registry>,
    dispatcher: Arc<Dispatcher>,
    terminals: Arc<Terminals>,
    conversations: Arc<Conversations>,
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}

fn git() -> Arc<dyn Git> {
    Arc::new(GitCli::new())
}

impl Core {
    /// 保存しない core（テスト・ブラウザ用の書き出しなど）。
    pub fn new() -> Self {
        let worktrees = Worktrees::open(git(), Box::new(MemoryRecordStore)).expect("メモリの記録は読める");
        Self::with_parts(PersistentBoard::in_memory(), Box::new(MemorySessionLog::default()), worktrees)
    }

    /// タスクの状態と会話の記録を SQLite（`path`）に保存する core。パスは呼び出し側（ADE）が決める（core は環境変数を読まない）。
    pub fn open(path: &Path) -> Result<Self, String> {
        let repo = SqliteTaskRepository::open(path).map_err(|e| e.to_string())?;
        let board = PersistentBoard::open(Box::new(repo)).map_err(|e| e.to_string())?;
        let log = SqliteSessionLog::open(path).map_err(|e| e.to_string())?;
        let worktrees = Worktrees::open(git(), Box::new(SqliteWorktreeStore::open(path)?))?;
        Ok(Self::with_parts(board, Box::new(log), worktrees))
    }

    fn with_parts(mut board: PersistentBoard, log: Box<dyn SessionLog>, worktrees: Worktrees) -> Self {
        // 会話の記録が残っている ID（消したタスクのもの）を、新しいタスクに使い回さない
        match log.sessions() {
            // 脇の会話（`side:<タスクの ID>`）だけが残っているものも数える
            Ok(sessions) => {
                board.retire(sessions.into_iter().map(|(s, _)| {
                    asterism_kernel::id::TaskId(s.strip_prefix("side:").map_or(s.clone(), str::to_string))
                }))
            }
            Err(e) => eprintln!("asterism: 会話の記録の一覧を読めません: {e}"),
        }
        let worktrees = Arc::new(worktrees);
        let terminals = Arc::new(Terminals::new(Arc::new(NativePty)));
        let log = Arc::new(Mutex::new(log));
        // エージェントとの会話: 記録の書き手はここ 1 か所（同じ記録を session.* のコマンドが読む）
        // エージェントはターミナルと同じログインシェルの PATH で探して起こす（Finder から起動した .app の PATH には Homebrew の npx・node が無い）
        let acp = AcpRuntime::with_path(|| std::env::join_paths(asterism_adapter_pty::which::search_dirs()).ok());
        let conversations = Conversations::new(Arc::new(acp), log.clone());
        let dispatcher = Arc::new(Dispatcher::new(worktrees.clone(), terminals.clone(), conversations.clone()));
        let mut registry = Registry::default();
        // 並びと保存を 1 つのロックで守る（分けると、2 つのスレッドの保存が前後してディスクが古くなりうる）
        let board = Arc::new(Mutex::new(board));
        for spec in asterism_task::commands::specs() {
            let (board, dispatcher, id) = (board.clone(), dispatcher.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| {
                let (value, events) = board.lock().unwrap_or_else(|e| e.into_inner()).run(&id, args)?;
                // 受け手（ワークツリーの片付けなど）の失敗は黙って捨てない: stderr と、コマンドの戻り値に出す
                let failures: Vec<String> = events.iter().flat_map(|e| dispatcher.dispatch(e)).collect();
                if failures.is_empty() {
                    return Ok(value);
                }
                failures.iter().for_each(|f| eprintln!("asterism: {f}"));
                Ok(json!({ "value": value, "receiverErrors": failures }))
            });
            registry.register(spec, handler).expect("asterism-task のコマンドは正しい ID を持つ");
        }
        for spec in asterism_session::agent_commands::specs() {
            let (conversations, id) = (conversations.clone(), spec.id.clone());
            let handler: Handler =
                Arc::new(move |args| asterism_session::agent_commands::run(&conversations, &id, args));
            registry.register(spec, handler).expect("asterism-session の会話のコマンドは正しい ID を持つ");
        }
        for spec in asterism_session::commands::specs() {
            let (log, id) = (log.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| {
                let mut log = log.lock().unwrap_or_else(|e| e.into_inner());
                asterism_session::commands::run(log.as_mut(), &id, args)
            });
            registry.register(spec, handler).expect("asterism-session のコマンドは正しい ID を持つ");
        }
        // ワークツリー: git は長く走りうるので、呼ぶ側（ADE）は別スレッドで呼ぶ
        // ターミナル: セッションはタスクとパネルごと。出力は Event に載せず、ADE が受け口（Channel）で付けたウィンドウにだけ送る
        for spec in asterism_terminal::commands::specs() {
            let (terminals, id) = (terminals.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| asterism_terminal::commands::run(&terminals, &id, args));
            registry.register(spec, handler).expect("asterism-terminal のコマンドは正しい ID を持つ");
        }
        for spec in asterism_worktree::commands::specs() {
            let (worktrees, dispatcher, id) = (worktrees.clone(), dispatcher.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| {
                let (value, events) = worktrees.run_with_events(&id, args)?;
                // 受け手は購読者だけ（失敗しない）。CLI で関連付け直しても、画面が情報の欄とソース管理を読み直せるように
                events.iter().for_each(|e| drop(dispatcher.dispatch(e)));
                Ok(value)
            });
            registry.register(spec, handler).expect("asterism-worktree のコマンドは正しい ID を持つ");
        }
        // ソース管理: git は長く走りうる（push はネットワーク）ので、呼ぶ側（ADE）は別スレッドで呼ぶ
        let scm_git = Arc::new(GitCli::new());
        for spec in asterism_scm::commands::specs() {
            let (git, id) = (scm_git.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| asterism_scm::commands::run(git.as_ref(), &id, args));
            registry.register(spec, handler).expect("asterism-scm のコマンドは正しい ID を持つ");
        }
        for spec in asterism_scm::files::specs() {
            let (files, id) = (scm_git.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| asterism_scm::files::run(files.as_ref(), &id, args));
            registry.register(spec, handler).expect("asterism-scm のファイル操作は正しい ID を持つ");
        }
        for spec in asterism_scm::conflicts::specs() {
            let (git, id) = (scm_git.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| asterism_scm::conflicts::run(git.as_ref(), &id, args));
            registry.register(spec, handler).expect("asterism-scm の衝突のコマンドは正しい ID を持つ");
        }
        // コミットのメッセージを作る: 設定のコマンド（claude -p など。数十秒かかる）を動かす。呼ぶ側（ADE）は別スレッドで呼ぶ
        for spec in asterism_scm::commit_message::specs() {
            let git = scm_git.clone();
            let handler: Handler = Arc::new(move |args| {
                // ターミナルと同じログインシェルの PATH（Finder から起動した .app の PATH には claude が無い。初めての 1 回だけ調べる）
                let path = std::env::join_paths(asterism_adapter_pty::which::search_dirs()).ok();
                asterism_scm::commit_message::run(git.as_ref(), &asterism_adapter_git::shell::Shell { path }, args)
            });
            registry.register(spec, handler).expect("asterism-scm のコミットのメッセージのコマンドは正しい ID を持つ");
        }
        // PR と Issue: gh を呼ぶ（ネットワーク）。呼ぶ側（ADE）は別スレッドで呼ぶ
        let gh = Arc::new(asterism_adapter_gh::GhCli::new());
        for spec in asterism_forge::commands::specs() {
            let (gh, id) = (gh.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| asterism_forge::commands::run(gh.as_ref(), &id, args));
            registry.register(spec, handler).expect("asterism-forge のコマンドは正しい ID を持つ");
        }
        // エージェントの過去のセッション: エージェント自身のファイル（~/.claude・~/.codex）を読むだけ
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
        let history = Arc::new(asterism_adapter_agent_history::AgentFiles::from_home(&home));
        for spec in asterism_agent_history::specs() {
            let (history, id) = (history.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| asterism_agent_history::run(history.as_ref(), &id, args));
            registry.register(spec, handler).expect("asterism-agent-history のコマンドは正しい ID を持つ");
        }
        Self { registry: RwLock::new(registry), dispatcher, terminals, conversations }
    }

    /// コマンドを実行する。処理を呼ぶ間は登録簿のロックを持たない（処理の中から別のコマンドを呼べるように）。
    /// コマンドの `when` は見ない（見るのはパレットとキー割り当て。`enabled`）。
    pub fn run(&self, id: &str, args: Value) -> CommandOutcome {
        let handler = self.registry.read().expect("lock").resolve(id)?;
        handler(args)
    }

    pub fn specs(&self) -> Vec<CommandSpec> {
        self.registry.read().expect("lock").specs()
    }

    /// 今の文脈で `when` が成り立つか。
    pub fn enabled(&self, id: &str, ctx: &Context) -> bool {
        self.registry.read().expect("lock").enabled(id, ctx)
    }

    /// core の外（画面・将来のプラグイン）がコマンドを登録する。core の中と同じ形（DESIGN §3.7）。
    pub fn register(&self, spec: CommandSpec, handler: Handler) -> Result<(), RegisterError> {
        self.registry.write().expect("lock").register(spec, handler)
    }

    pub fn unregister(&self, id: &str) -> bool {
        self.registry.write().expect("lock").unregister(id)
    }

    /// イベントを受け取る。
    /// エージェントとの会話（ADE が承認ルールの判定を差し込む・終了で全部止めるのに使う）。
    pub fn conversations(&self) -> Arc<Conversations> {
        self.conversations.clone()
    }

    /// ターミナルのセッション（ADE が出力の受け口を付ける・前面のコマンドを見る・終了で全部止めるのに使う）。
    pub fn terminals(&self) -> Arc<Terminals> {
        self.terminals.clone()
    }

    /// アプリを閉じたとき・休止したときのターミナルの出力を `dir` に残す（ADE が起動時に。次に開いたときに戻す）。
    pub fn keep_terminal_output(&self, dir: std::path::PathBuf) {
        self.terminals.set_store(Arc::new(asterism_adapter_pty::saved_store::FileSavedStore::new(dir)));
    }

    pub fn subscribe(&self, s: Subscriber) {
        self.dispatcher.subscribe(s);
    }
}
