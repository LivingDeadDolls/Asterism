//! テスト用の偽の gh。ネットワークにも GitHub にも触らない。
//! - `FAKE_GH_LOG` のファイルに、受けた引数を 1 行ずつ足す
//! - `FAKE_GH_STATE` のファイルがあれば「今のブランチに PR がある」とみなす（`pr create` で作る）
//! - `pr create` → URL を出す / `pr view --json …` → PR の JSON か「no pull requests found」/ `issue list --json …` → Issue の JSON

use std::{env, fs, io::Write, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Ok(log) = env::var("FAKE_GH_LOG")
        && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(f, "{}", args.join(" "));
    }
    let state = env::var("FAKE_GH_STATE").ok();
    let has_pr = state.as_deref().is_some_and(|s| fs::metadata(s).is_ok());
    let draft = args.iter().any(|a| a == "--draft");
    match (args.first().map(String::as_str), args.get(1).map(String::as_str)) {
        (Some("pr"), Some("create")) => {
            if let Some(s) = &state {
                let _ = fs::write(s, if draft { "draft" } else { "open" });
            }
            println!("https://example.invalid/owner/repo/pull/12");
            ExitCode::SUCCESS
        }
        (Some("pr"), Some("view")) if has_pr => {
            let is_draft = state.as_deref().and_then(|s| fs::read_to_string(s).ok()).is_some_and(|s| s == "draft");
            println!(
                r#"{{"isDraft":{is_draft},"number":12,"state":"OPEN","url":"https://example.invalid/owner/repo/pull/12"}}"#
            );
            ExitCode::SUCCESS
        }
        (Some("pr"), Some("view")) => {
            eprintln!("no pull requests found for branch \"asterism/fix\"");
            ExitCode::FAILURE
        }
        (Some("issue"), Some("view")) if args.get(2).map(String::as_str) == Some("404") => {
            eprintln!("GraphQL: Could not resolve to an issue or pull request with the number of 404.");
            ExitCode::FAILURE
        }
        (Some("issue"), Some("view")) => {
            println!(
                r#"{{"body":"本文","number":{},"state":"CLOSED","title":"Fix login redirect","url":"https://github.com/octo/app/issues/{}"}}"#,
                args[2], args[2]
            );
            ExitCode::SUCCESS
        }
        (Some("--version"), _) => {
            println!("gh version 2.0.0 (fake)");
            ExitCode::SUCCESS
        }
        (Some("auth"), Some("status")) => {
            println!(
                r#"{{"hosts":{{"github.com":[{{"active":true,"gitProtocol":"https","host":"github.com","login":"octocat","scopes":"repo, read:org","state":"success","tokenSource":"keyring"}}]}}}}"#
            );
            ExitCode::SUCCESS
        }
        (Some("issue"), Some("list")) => {
            println!(
                r#"[{{"author":{{"login":"alice"}},"labels":[{{"name":"bug"}}],"number":3,"title":"ログインできない"}},{{"author":null,"labels":[],"number":1,"title":"README"}}]"#
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("fake-gh: 知らない引数です: {}", args.join(" "));
            ExitCode::from(2)
        }
    }
}
