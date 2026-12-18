//! core のコマンドの説明（ID・名前・引数の JSON Schema）を JSON に書き出す。
//! ブラウザ用の偽の core（ui/src/adapters/fake/FakeCoreAdapter.ts）とそのテストが読む。CI で差分を検査する。
//! 使い方: `cargo run -p asterism-core --bin export-commands -- ui/src/domain`

use std::{fs, path::PathBuf};

use asterism_core::core::Core;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let json = serde_json::to_string_pretty(&Core::new().specs()).expect("JSON");
    let path = dir.join("core-commands.json");
    fs::write(&path, json + "\n").unwrap_or_else(|e| panic!("{} に書けない: {e}", path.display()));
}
