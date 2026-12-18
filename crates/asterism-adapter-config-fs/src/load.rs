use asterism_config::{snapshot::ConfigSnapshot, warning::ConfigWarning};
use asterism_kernel::layer::Layer;

use crate::{context::ConfigContext, edit::version_of, paths::ConfigPaths, profiles::ProfileChoice, read::read_layer};

/// 文脈に合う階層のファイルを読み、合成した設定を返す。
pub fn load_snapshot(paths: &ConfigPaths, ctx: &ConfigContext) -> ConfigSnapshot {
    let mut layers = vec![];
    let mut read_warnings = vec![];
    // 選択のファイルが壊れていると default のプロファイルを読む。黙って別の設定にならないように知らせる
    if let Ok(text) = std::fs::read_to_string(paths.profile_choice())
        && let Err(e) = toml::from_str::<ProfileChoice>(&text)
    {
        read_warnings.push(ConfigWarning {
            layer: None,
            path: paths.profile_choice().display().to_string(),
            message: format!("読めないため、設定プロファイルは default を使います: {e}"),
        });
    }
    let mut versions = std::collections::BTreeMap::new();
    for layer in [Layer::Global, Layer::Repo, Layer::Task] {
        let Some(file) = paths.file_for(layer, ctx) else { continue };
        // 書き込みの照合に使う版は、解析したのと同じ中身から作る（無いファイルは空の中身）
        let (text, parsed) = read_layer(&file, layer);
        versions.insert(layer, version_of(&text));
        match parsed {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_choice_file_and_a_dangling_config_link_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(dir.path());
        std::fs::write(paths.profile_choice(), "repos = { broken").unwrap();
        std::os::unix::fs::symlink(dir.path().join("gone.toml"), paths.global()).unwrap();
        let warnings = load_snapshot(&paths, &ConfigContext::default()).warnings;
        assert!(warnings.iter().any(|w| w.path.ends_with("profiles.toml")), "{warnings:?}");
        assert!(warnings.iter().any(|w| w.path.ends_with("config.toml")), "{warnings:?}");
    }
}
