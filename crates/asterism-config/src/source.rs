use asterism_domain::layer::Layer;
use toml::Table;

use crate::model::Config;

/// 1 つの階層から読んだ、合成前の TOML。
#[derive(Debug, Clone)]
pub struct LayerSource {
    pub layer: Layer,
    pub table: Table,
}

impl LayerSource {
    pub fn new(layer: Layer, table: Table) -> Self {
        Self { layer, table }
    }

    /// 既定値の階層。
    pub fn defaults() -> Self {
        let table = Table::try_from(Config::default()).expect("Config::default() は TOML にできる");
        Self::new(Layer::Default, table)
    }
}
