use std::path::{Path, PathBuf};

use asterism_kernel::layer::Layer;

use crate::context::ConfigContext;

/// 設定ファイルの置き場所。テストでは一時ディレクトリを渡す。
#[derive(Debug, Clone)]
pub struct ConfigPaths {
    pub home: PathBuf,
}

impl ConfigPaths {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }

    /// `ASTERISM_HOME`、なければ `~/.asterism`。
    pub fn from_env() -> Option<Self> {
        let home = std::env::var_os("ASTERISM_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".asterism")))?;
        Some(Self::new(home))
    }

    pub fn global(&self) -> PathBuf {
        self.home.join("config.toml")
    }

    /// 配色テーマのファイル（`<名前>.toml`）の置き場所。
    pub fn themes_dir(&self) -> PathBuf {
        self.home.join("themes")
    }

    pub fn tasks_dir(&self) -> PathBuf {
        self.home.join("tasks")
    }

    /// その階層のファイル。文脈が足りなければ None。
    pub fn file_for(&self, layer: Layer, ctx: &ConfigContext) -> Option<PathBuf> {
        match layer {
            Layer::Default => None,
            Layer::Global => Some(self.global()),
            Layer::Repo => ctx.repo_root.as_ref().map(|root| root.join(".asterism.toml")),
            Layer::Task => match (&ctx.repo_name, &ctx.task) {
                (Some(repo), Some(task)) => Some(self.tasks_dir().join(repo).join(format!("{task}.toml"))),
                _ => None,
            },
        }
    }
}
