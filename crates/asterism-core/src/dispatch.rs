use std::sync::{Arc, Mutex};

use asterism_kernel::event::Event;
use asterism_session::conversations::Conversations;
use asterism_terminal::terminals::Terminals;
use asterism_worktree::service::Worktrees;

use crate::routes::{Receiver, receivers};

pub type Subscriber = Arc<dyn Fn(&Event) + Send + Sync>;

/// イベントを対応表のとおりに配る。
pub struct Dispatcher {
    subscribers: Mutex<Vec<Subscriber>>,
    worktrees: Arc<Worktrees>,
    terminals: Arc<Terminals>,
    conversations: Arc<Conversations>,
}

impl Dispatcher {
    pub fn new(worktrees: Arc<Worktrees>, terminals: Arc<Terminals>, conversations: Arc<Conversations>) -> Self {
        Self { subscribers: Mutex::default(), worktrees, terminals, conversations }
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
                Receiver::TerminalClose => {
                    // ワークツリーを片付けるなら、その中で動いているシェルを先に止める
                    if let Event::TaskMarkedDone { task, cleanup } = event
                        && *cleanup != asterism_kernel::event::Cleanup::None
                    {
                        self.terminals.close_task(&task.0);
                    }
                    if let Event::TaskRemoved { task } = event {
                        self.terminals.close_task(&task.0);
                    }
                }
                Receiver::AgentStop => {
                    // ワークツリーを片付けるなら、その中で動いているエージェントを先に止める（動いていなければ何もしない）
                    if let Event::TaskMarkedDone { task, cleanup } = event
                        && *cleanup != asterism_kernel::event::Cleanup::None
                    {
                        let _ = self.conversations.stop(&task.0);
                    }
                    if let Event::TaskRemoved { task } = event {
                        let _ = self.conversations.stop(&task.0);
                    }
                }
                Receiver::WorktreeForget => {
                    if let Event::TaskRemoved { task } = event
                        && let Err(e) = self.worktrees.forget(&task.0)
                    {
                        failures.push(format!("{} のワークツリーの記録を削除できません: {e}", task.0));
                    }
                }
                Receiver::WorktreeCleanup => {
                    if let Event::TaskMarkedDone { task, cleanup } = event
                        && let Err(e) = self.worktrees.cleanup(&task.0, *cleanup)
                    {
                        failures.push(format!("{} のワークツリーをクリーンアップできません: {e}", task.0));
                    }
                }
            }
        }
        failures
    }
}
