use std::sync::{Arc, Mutex};

use asterism_kernel::event::Event;

use crate::routes::{Receiver, receivers};

pub type Subscriber = Arc<dyn Fn(&Event) + Send + Sync>;

/// イベントを対応表のとおりに配る。
#[derive(Default)]
pub struct Dispatcher {
    subscribers: Mutex<Vec<Subscriber>>,
}

impl Dispatcher {
    pub fn subscribe(&self, s: Subscriber) {
        self.subscribers.lock().expect("lock").push(s);
    }

    pub fn dispatch(&self, event: &Event) {
        for r in receivers(event.kind()) {
            match r {
                Receiver::Subscribers => {
                    // 受け手の中で購読が増えても固まらないよう、写してからロックを放して呼ぶ
                    let subs = self.subscribers.lock().expect("lock").clone();
                    subs.iter().for_each(|s| s(event));
                }
            }
        }
    }
}
