use std::collections::BTreeMap;

use asterism_kernel::layer::Layer;

/// キー（`a.b.c` や `a.b[0]`）ごとに、値を決めた階層。
pub type Provenance = BTreeMap<String, Layer>;

/// `key` が `path` 自身か、その下のキーか。
pub fn is_under(key: &str, path: &str) -> bool {
    key == path || key.strip_prefix(path).is_some_and(|rest| rest.starts_with('.') || rest.starts_with('['))
}

/// 解決時に捨てた配列要素を取り除き、後ろの番号を詰める。
pub fn drop_array_element(prov: &mut Provenance, array_path: &str, index: usize) {
    let prefix = format!("{array_path}[");
    let entries: Vec<(usize, Layer)> = prov
        .iter()
        .filter_map(|(k, l)| k.strip_prefix(&prefix)?.strip_suffix(']')?.parse().ok().map(|i| (i, *l)))
        .collect();
    prov.retain(|k, _| !k.starts_with(&prefix));
    for (i, layer) in entries.into_iter().filter(|(i, _)| *i != index) {
        let j = if i > index { i - 1 } else { i };
        prov.insert(format!("{array_path}[{j}]"), layer);
    }
}
