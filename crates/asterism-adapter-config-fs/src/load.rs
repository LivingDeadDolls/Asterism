use asterism_config::snapshot::ConfigSnapshot;
use asterism_kernel::layer::Layer;

use crate::{context::ConfigContext, paths::ConfigPaths, read::read_layer};

/// 文脈に合う階層のファイルを読み、合成した設定を返す。
pub fn load_snapshot(paths: &ConfigPaths, ctx: &ConfigContext) -> ConfigSnapshot {
    let mut layers = vec![];
    let mut read_warnings = vec![];
    for layer in [Layer::Global, Layer::Repo, Layer::Task] {
        let Some(file) = paths.file_for(layer, ctx) else { continue };
        match read_layer(&file, layer) {
            Ok(Some(src)) => layers.push(src),
            Ok(None) => {}
            Err(w) => read_warnings.push(w),
        }
    }
    let mut snapshot = ConfigSnapshot::build_for(layers, ctx.agent.as_deref());
    snapshot.warnings.splice(0..0, read_warnings);
    snapshot
}
