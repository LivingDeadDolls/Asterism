//! ターミナルの前面のコマンドを低い頻度で見て、変わったものだけを付けた受け口に知らせる（タブ名・閉じる前の確認に使う）。
//! あわせて、入力待ちのまま使われていないエージェントの TUI を休止する（設定 terminal.hibernate_after_minutes）。

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use asterism_adapter_config_fs::{context::ConfigContext, load::load_snapshot, paths::ConfigPaths};
use asterism_terminal::terminals::Terminals;

const INTERVAL: Duration = Duration::from_secs(1);
/// 休止を確かめる間隔（設定はグローバルの値を読む）
const HIBERNATE_CHECK: Duration = Duration::from_secs(30);

pub fn start(terminals: Arc<Terminals>, paths: ConfigPaths) {
    std::thread::spawn(move || {
        let mut last_check = Instant::now();
        loop {
            std::thread::sleep(INTERVAL);
            terminals.poll_status();
            if last_check.elapsed() < HIBERNATE_CHECK {
                continue;
            }
            last_check = Instant::now();
            // shortcut: グローバルの設定だけを見る（タスクやリポジトリの階層で変えても効かない）。階層ごとに要るなら、ターミナルの文脈で読む
            let minutes = load_snapshot(&paths, &ConfigContext::default()).config.terminal.hibernate_after_minutes;
            if minutes > 0 {
                terminals.hibernate_idle(Duration::from_secs(u64::from(minutes) * 60));
            }
        }
    });
}
