use std::sync::{Arc, Mutex};

use asterism_kernel::event::Event;
use asterism_worktree::service::Worktrees;

use crate::routes::{Receiver, receivers};

pub type Subscriber = Arc<dyn Fn(&Event) + Send + Sync>;

/// イベントを対応表のとおりに配る。
pub struct Dispatcher {
    subscribers: Mutex<Vec<Subscriber>>,
    worktrees: Arc<Worktrees>,
}

impl Dispatcher {
    pub fn new(worktrees: Arc<Worktrees>) -> Self {
        Self { subscribers: Mutex::default(), worktrees }
    }

    pub fn subscribe(&self, s: Subscriber) {
        self.subscribers.lock().expect("lock").push(s);
    }

    /// 配り、受け手の失敗（の説明）を返す。失敗しても、ほかの受け手には配る。
    pub fn dispatch(&self, event: &Event) -> Vec<String> {
        let mut failures = vec![];
        for r in receivers(event.kind()) {
            match r {
                Receiver::Subscribers => {
                    // 受け手の中で購読が増えても固まらないよう、写してからロックを放して呼ぶ
                    let subs = self.subscribers.lock().expect("lock").clone();
                    subs.iter().for_each(|s| s(event));
                }
                Receiver::WorktreeCleanup => {
                    if let Event::TaskMarkedDone { task, cleanup } = event
                        && let Err(e) = self.worktrees.cleanup(&task.0, *cleanup)
                    {
                        failures.push(format!("{} のワークツリーを片付けられません: {e}", task.0));
                    }
                }
            }
        }
        failures
    }
}
