//! `when` 式（VS Code と同じ演算子）。仕様の細部は docs/overnight-log.md の仮決めと、
//! tests/when-cases.json（Rust と TypeScript の両方が読む期待値）にある。

pub mod ast;
pub mod eval;
pub mod parse;

pub use eval::Context;
pub use parse::ParseError;

/// 読んで評価する。空の式は常に真。
pub fn evaluate(src: &str, ctx: &Context) -> Result<bool, ParseError> {
    if src.trim().is_empty() {
        return Ok(true);
    }
    Ok(eval::eval(&parse::parse(src)?, ctx))
}

/// 構文だけを検査する（正規表現が読めるかも見る）。
pub fn validate(src: &str) -> Result<(), ParseError> {
    if src.trim().is_empty() {
        return Ok(());
    }
    let e = parse::parse(src)?;
    let mut bad = None;
    walk(&e, &mut |x| {
        if let ast::Expr::Matches { pattern, flags, .. } = x
            && !eval::regex_is_valid(pattern, flags)
        {
            bad = Some(pattern.clone());
        }
    });
    match bad {
        Some(p) => Err(ParseError { at: 0, message: format!("正規表現 /{p}/ を読めない") }),
        None => Ok(()),
    }
}

fn walk(e: &ast::Expr, f: &mut impl FnMut(&ast::Expr)) {
    f(e);
    match e {
        ast::Expr::Not(x) => walk(x, f),
        ast::Expr::And(a, b) | ast::Expr::Or(a, b) => {
            walk(a, f);
            walk(b, f);
        }
        _ => {}
    }
}
