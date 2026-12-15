//! `cargo run -p asterism-config --bin export-schema -- <出力先ディレクトリ>`
//! schema.json と defaults.json を書き出す。フロントの型生成とブラウザ版のモックが使う。

use std::{fs, path::PathBuf};

use asterism_config::{model::Config, schema::config_schema};

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("出力先ディレクトリを指定してください"));
    fs::create_dir_all(&dir).expect("出力先を作れない");
    let write = |name: &str, value: serde_json::Value| {
        let text = serde_json::to_string_pretty(&value).expect("JSON にできる") + "\n";
        fs::write(dir.join(name), text).expect("書き込めない");
    };
    write("schema.json", config_schema());
    write("defaults.json", serde_json::to_value(Config::default()).expect("JSON にできる"));
}
