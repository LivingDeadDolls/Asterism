use serde_json::Value as Json;
use toml_edit::{Array, ArrayOfTables, InlineTable, Item, Table, Value};

/// 設定画面から来た JSON を、TOML の項目に変える。
/// オブジェクトは `[table]`、オブジェクトの配列は `[[array]]`、それより内側はインラインで書く。
pub fn to_item(json: &Json) -> Option<Item> {
    match json {
        Json::Object(map) => {
            let mut table = Table::new();
            for (k, v) in map {
                if let Some(value) = to_value(v) {
                    table.insert(k, Item::Value(value));
                }
            }
            Some(Item::Table(table))
        }
        Json::Array(items) if !items.is_empty() && items.iter().all(Json::is_object) => {
            let mut array = ArrayOfTables::new();
            for item in items {
                if let Some(Item::Table(t)) = to_item(item) {
                    array.push(t);
                }
            }
            Some(Item::ArrayOfTables(array))
        }
        other => to_value(other).map(Item::Value),
    }
}

fn to_value(json: &Json) -> Option<Value> {
    Some(match json {
        Json::Null => return None,
        Json::Bool(b) => Value::from(*b),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::from(i),
            None => Value::from(n.as_f64()?),
        },
        Json::String(s) => Value::from(s.as_str()),
        Json::Array(items) => Value::Array(items.iter().filter_map(to_value).collect::<Array>()),
        Json::Object(map) => {
            let mut table = InlineTable::new();
            for (k, v) in map {
                if let Some(value) = to_value(v) {
                    table.insert(k, value);
                }
            }
            Value::InlineTable(table)
        }
    })
}
