use asterism_config::snapshot::ConfigSnapshot;
use asterism_kernel::layer::Layer;

use crate::{context::ConfigContext, edit::version_of, paths::ConfigPaths, read::read_layer};

/// 文脈に合う階層のファイルを読み、合成した設定を返す。
pub fn load_snapshot(paths: &ConfigPaths, ctx: &ConfigContext) -> ConfigSnapshot {
    let mut layers = vec![];
    let mut read_warnings = vec![];
    let mut versions = std::collections::BTreeMap::new();
    for layer in [Layer::Global, Layer::Repo, Layer::Task] {
        let Some(file) = paths.file_for(layer, ctx) else { continue };
        // 書き込みの照合に使う版（無いファイルは空の中身）
        versions.insert(layer, version_of(&std::fs::read_to_string(&file).unwrap_or_default()));
        match read_layer(&file, layer) {
            Ok(Some(src)) => layers.push(src),
            Ok(None) => {}
            Err(w) => read_warnings.push(w),
        }
    }
    let mut snapshot = ConfigSnapshot::build_for(layers, ctx.agent.as_deref());
    snapshot.warnings.splice(0..0, read_warnings);
    snapshot.versions = versions;
    snapshot
}
