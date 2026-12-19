//! ターミナルの前面のコマンドを低い頻度で見て、変わったものだけを付けた受け口に知らせる（タブ名・閉じる前の確認に使う）。

use std::{sync::Arc, time::Duration};

use asterism_terminal::terminals::Terminals;

const INTERVAL: Duration = Duration::from_secs(1);

pub fn start(terminals: Arc<Terminals>) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(INTERVAL);
            terminals.poll_status();
        }
    });
}
