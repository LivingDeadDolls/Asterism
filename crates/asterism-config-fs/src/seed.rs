use std::{io, path::Path};

use crate::atomic::atomic_write;

const GLOBAL_SAMPLE: &str = r##"# Asterism のグローバル設定。スキーマ: ui/src/domain/config/schema.json
# 書いていない項目は既定値になる。保存するとアプリに即時反映される。

[appearance]
accent = "#5eead4"

[approval]
mode = "supervised"

# どこでも rm -rf は拒否する。locked なので、リポジトリやタスクの設定では外せない
[[approval.rules]]
command = "rm -rf*"
action = "deny"
locked = true
"##;

const REPO_SAMPLE: &str = r##"# リポジトリ単位の設定（モック用のサンプル）

[[approval.rules]]
kind = "execute"
command = "npm test*"
action = "allow"

[[approval.rules]]
paths = ["**/.env*"]
action = "deny"

[worktree.setup]
copy = [".env.example"]
commands = ["npm install"]
"##;

/// ファイルがなければサンプルを書く。既存のファイルには触らない。
pub fn seed_if_missing(path: &Path, repo: bool) -> io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    atomic_write(path, if repo { REPO_SAMPLE } else { GLOBAL_SAMPLE })
}
