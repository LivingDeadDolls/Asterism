use serde_json::{Map, Value};

use super::ast::{CompareOp, Expr, Literal};

/// `when` 式を評価するときの文脈。値は真偽値・文字列・数値・配列・オブジェクト。
pub type Context = Map<String, Value>;

/// 構文木を文脈で評価する。キーがない・型が合わないときは偽（`!=` と `not in` は真）。
pub fn eval(e: &Expr, ctx: &Context) -> bool {
    match e {
        Expr::True => true,
        Expr::False => false,
        Expr::Key(k) => ctx.get(k).is_some_and(truthy),
        Expr::Not(x) => !eval(x, ctx),
        Expr::And(a, b) => eval(a, ctx) && eval(b, ctx),
        Expr::Or(a, b) => eval(a, ctx) || eval(b, ctx),
        Expr::Compare { key, op, value } => compare(ctx.get(key), *op, value),
        Expr::Matches { key, pattern, flags } => match ctx.get(key) {
            Some(Value::String(s)) => regex_for(pattern, flags).is_some_and(|r| r.is_match(s)),
            _ => false,
        },
        Expr::In { key, container, negated } => contains(ctx.get(container), ctx.get(key)) != *negated,
    }
}

/// JavaScript の真偽の決まりに合わせる（null・false・0・空文字が偽）。
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn compare(v: Option<&Value>, op: CompareOp, lit: &Literal) -> bool {
    match op {
        CompareOp::Eq => v.is_some_and(|v| equals(v, lit)),
        CompareOp::Ne => !v.is_some_and(|v| equals(v, lit)),
        _ => {
            let (Some(a), Literal::Str(b)) = (v.and_then(number), lit) else { return false };
            let Ok(b) = b.parse::<f64>() else { return false };
            match op {
                CompareOp::Gt => a > b,
                CompareOp::Ge => a >= b,
                CompareOp::Lt => a < b,
                CompareOp::Le => a <= b,
                CompareOp::Eq | CompareOp::Ne => unreachable!(),
            }
        }
    }
}

/// 右辺は文字列として比べる（文脈の数値 1 と右辺の `1` は等しい）。`true` / `false` だけは真偽値。
fn equals(v: &Value, lit: &Literal) -> bool {
    match (v, lit) {
        (Value::Bool(a), Literal::Bool(b)) => a == b,
        (Value::String(a), Literal::Str(b)) => a == b,
        (Value::Number(a), Literal::Str(b)) => b.parse::<f64>().ok() == a.as_f64(),
        (Value::Bool(a), Literal::Str(b)) => a.to_string() == *b,
        _ => false,
    }
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

fn contains(container: Option<&Value>, item: Option<&Value>) -> bool {
    let Some(item) = item else { return false };
    let as_str = match item {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => return false,
    };
    match container {
        Some(Value::Array(xs)) => xs.iter().any(|x| x == item),
        Some(Value::Object(m)) => m.contains_key(&as_str),
        _ => false,
    }
}

/// フラグ i・m・s を正規表現の頭に付ける。u は常に Unicode なので無視、g・y は VS Code と同じく無視。
fn regex_for(pattern: &str, flags: &str) -> Option<regex::Regex> {
    let inline: String = flags.chars().filter(|c| "ims".contains(*c)).collect();
    let src = if inline.is_empty() { pattern.to_string() } else { format!("(?{inline}){pattern}") };
    regex::Regex::new(&src).ok()
}

/// 正規表現として読めるか（構文の検査で使う）。
pub(crate) fn regex_is_valid(pattern: &str, flags: &str) -> bool {
    regex_for(pattern, flags).is_some()
}
