use asterism_domain::layer::Layer;
use serde::Serialize;

/// 読み込みや検証で捨てた値の報告。捨てた値以外はそのまま使われる。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConfigWarning {
    pub layer: Option<Layer>,
    /// 例: `terminal.font_size`、`approval.rules[2]`
    pub path: String,
    pub message: String,
}
