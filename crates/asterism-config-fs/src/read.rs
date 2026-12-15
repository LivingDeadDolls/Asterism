use std::{io, path::Path};

use asterism_config::{source::LayerSource, warning::ConfigWarning};
use asterism_domain::layer::Layer;

/// 1 階層分のファイルを読む。ファイルがなければ None、構文エラーなら警告だけ返す。
pub fn read_layer(path: &Path, layer: Layer) -> Result<Option<LayerSource>, ConfigWarning> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(warn(path, layer, format!("読めません: {e}"))),
    };
    text.parse::<toml::Table>()
        .map(|table| Some(LayerSource::new(layer, table)))
        .map_err(|e| warn(path, layer, format!("TOML の構文エラーのため、このファイル全体を無視しました: {e}")))
}

fn warn(path: &Path, layer: Layer, message: String) -> ConfigWarning {
    ConfigWarning { layer: Some(layer), path: path.display().to_string(), message }
}
