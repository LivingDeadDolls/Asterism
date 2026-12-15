use std::sync::{Arc, Mutex, RwLock};

use asterism_command::{
    registry::{Handler, RegisterError, Registry},
    when::Context,
};
use asterism_kernel::command::{CommandOutcome, CommandSpec};
use asterism_task::board::TaskBoard;
use serde_json::Value;

use crate::dispatch::{Dispatcher, Subscriber};

/// 組み立て役。責務の crate のコマンドを登録簿に載せ、出たイベントを配る。自分ではロジックを持たない。
pub struct Core {
    registry: RwLock<Registry>,
    dispatcher: Arc<Dispatcher>,
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}

impl Core {
    pub fn new() -> Self {
        let dispatcher = Arc::new(Dispatcher::default());
        let mut registry = Registry::default();
        let board = Arc::new(Mutex::new(TaskBoard::default()));
        for spec in asterism_task::commands::specs() {
            let (board, dispatcher, id) = (board.clone(), dispatcher.clone(), spec.id.clone());
            let handler: Handler = Arc::new(move |args| {
                let (value, events) = asterism_task::commands::run(&mut board.lock().expect("lock"), &id, args)?;
                events.iter().for_each(|e| dispatcher.dispatch(e));
                Ok(value)
            });
            registry.register(spec, handler).expect("asterism-task のコマンドは正しい ID を持つ");
        }
        Self { registry: RwLock::new(registry), dispatcher }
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
    pub fn subscribe(&self, s: Subscriber) {
        self.dispatcher.subscribe(s);
    }
}
