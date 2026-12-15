//! 実際の workspace を `cargo metadata` で読み、依存の表（boundaries.toml）と突き合わせる。

use std::process::Command;

use asterism_boundaries::{check::check, graph::Graph, table::Table};

fn table() -> Table {
    Table::parse(include_str!("../boundaries.toml")).expect("boundaries.toml を読めない")
}

fn graph() -> Graph {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata を実行できない");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    Graph::from_metadata(&serde_json::from_slice(&out.stdout).expect("JSON")).expect("metadata の形")
}

#[test]
fn workspace_follows_the_dependency_table() {
    let violations = check(&table(), &graph());
    assert!(violations.is_empty(), "依存の表に反している:\n{}", violations.join("\n"));
}

#[test]
fn exceptions_are_only_the_known_ones() {
    let exceptions: Vec<String> =
        table().crates.iter().flat_map(|(name, e)| e.exceptions.iter().map(move |x| format!("{name} → {x}"))).collect();
    // 例外を増やすときは、理由を boundaries.toml に書き、ここも直す
    assert_eq!(exceptions, ["asterism-config → asterism-approval"]);
}
