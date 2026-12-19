use std::{io, path::Path};

use asterism_config::{source::LayerSource, warning::ConfigWarning};
use asterism_kernel::layer::Layer;

/// 1 階層分のファイルを読み、その中身（無ければ空）も返す（書き込みの照合の版を、同じ中身から作るため）。
/// ファイルがなければ None、構文エラーなら警告だけ返す。
pub fn read_layer(path: &Path, layer: Layer) -> (String, Result<Option<LayerSource>, ConfigWarning>) {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        // 先の無いリンクは、無いファイルと違って黙らない（dotfiles の張り忘れに気付けるように）
        Err(e) if e.kind() == io::ErrorKind::NotFound && std::fs::symlink_metadata(path).is_err() => {
            return (String::new(), Ok(None));
        }
        Err(e) => return (String::new(), Err(warn(path, layer, format!("読み込めません: {e}")))),
    };
    let parsed = parse_layer(path, layer, &text);
    (text, parsed)
}

fn parse_layer(path: &Path, layer: Layer, text: &str) -> Result<Option<LayerSource>, ConfigWarning> {
    text.parse::<toml::Table>()
        .map(|table| Some(LayerSource::new(layer, table)))
        .map_err(|e| warn(path, layer, format!("TOML の構文エラーのため、このファイル全体を無視しました: {e}")))
}

fn warn(path: &Path, layer: Layer, message: String) -> ConfigWarning {
    ConfigWarning { layer: Some(layer), path: path.display().to_string(), message }
}
