//! when-cases.json（TypeScript の評価器と共有の期待値）を Rust の評価器で確かめる。

use asterism_command::when::{Context, evaluate, validate};
use serde_json::Value;

fn cases() -> Value {
    serde_json::from_str(include_str!("when-cases.json")).expect("when-cases.json")
}

#[test]
fn shared_cases_evaluate_as_expected() {
    let all = cases();
    let ctx: Context = all["context"].as_object().unwrap().clone();
    for c in all["cases"].as_array().unwrap() {
        let expr = c["expr"].as_str().unwrap();
        let got = evaluate(expr, &ctx).unwrap_or_else(|e| panic!("`{expr}` を読めない: {e}"));
        assert_eq!(got, c["expected"].as_bool().unwrap(), "`{expr}`");
    }
    for c in all["objectCases"].as_array().unwrap() {
        let expr = c["expr"].as_str().unwrap();
        let ctx: Context = c["context"].as_object().unwrap().clone();
        assert_eq!(evaluate(expr, &ctx).unwrap(), c["expected"].as_bool().unwrap(), "`{expr}`");
    }
}

#[test]
fn shared_error_cases_are_rejected() {
    for e in cases()["errors"].as_array().unwrap() {
        let expr = e.as_str().unwrap();
        assert!(validate(expr).is_err(), "`{expr}` は構文の誤りになるはず");
    }
}
