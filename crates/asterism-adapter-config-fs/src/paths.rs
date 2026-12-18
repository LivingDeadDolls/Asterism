use std::path::{Path, PathBuf};

use asterism_kernel::layer::Layer;

use crate::{
    context::ConfigContext,
    profiles::{current_profile, profile_file},
};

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

    /// 設定プロファイル（既定以外のグローバル階層のファイル）の置き場所。
    pub fn profiles_dir(&self) -> PathBuf {
        self.home.join("profiles")
    }

    /// どの設定プロファイルを使うかを書くファイル。
    pub fn profile_choice(&self) -> PathBuf {
        self.home.join("profiles.toml")
    }

    /// 配色テーマのファイル（`<名前>.toml`）の置き場所。
    pub fn themes_dir(&self) -> PathBuf {
        self.home.join("themes")
    }

    /// 背景画像（`appearance.translucency.image`）をコピーして置く場所。
    pub fn backgrounds_dir(&self) -> PathBuf {
        self.home.join("backgrounds")
    }

    pub fn tasks_dir(&self) -> PathBuf {
        self.home.join("tasks")
    }

    /// 設定に書いたパス（`worktree.root` など）を絶対パスにする。`~/.asterism` で始まれば ASTERISM_HOME に、
    /// ほかの `~/` は利用者のホームに読み替える（確認用の ASTERISM_HOME で動かしたとき、実物の ~/.asterism に書かないように）。
    /// 相対パスは、どこから見るかで別の場所になるので None。
    pub fn expand_user_path(&self, s: &str, user_home: Option<&Path>) -> Option<PathBuf> {
        if s == "~/.asterism" {
            return Some(self.home.clone());
        }
        if let Some(rest) = s.strip_prefix("~/.asterism/") {
            return Some(self.home.join(rest));
        }
        if let Some(rest) = s.strip_prefix("~/") {
            return user_home.map(|h| h.join(rest));
        }
        Path::new(s).is_absolute().then(|| PathBuf::from(s))
    }

    /// その階層のファイル。文脈が足りなければ None。
    pub fn file_for(&self, layer: Layer, ctx: &ConfigContext) -> Option<PathBuf> {
        match layer {
            Layer::Default => None,
            // グローバル階層は、文脈で選んだ設定プロファイルのファイル（既定は config.toml）
            Layer::Global => Some(profile_file(self, &current_profile(self, ctx))),
            Layer::Repo => ctx.repo_root.as_ref().map(|root| root.join(".asterism.toml")),
            // リポジトリ名とタスクは 1 つのパスの要素に限る（`..`・`/`・絶対パスで tasks の外を指さないように）
            Layer::Task => match (&ctx.repo_name, &ctx.task) {
                (Some(repo), Some(task)) if single_component(repo) && single_component(task) => {
                    Some(self.tasks_dir().join(repo).join(format!("{task}.toml")))
                }
                _ => None,
            },
        }
    }
}

/// 1 つの普通のパスの要素か（空・`.`・`..`・区切りを含むもの・絶対パスは違う）
fn single_component(s: &str) -> bool {
    let mut parts = Path::new(s).components();
    matches!((parts.next(), parts.next()), (Some(std::path::Component::Normal(_)), None)) && !s.contains(['/', '\\'])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_task_file_stays_under_the_tasks_folder() {
        let paths = ConfigPaths::new("/tmp/ah");
        let ctx = |repo: &str, task: &str| ConfigContext {
            repo_name: Some(repo.into()),
            task: Some(task.into()),
            ..ConfigContext::default()
        };
        assert_eq!(paths.file_for(Layer::Task, &ctx("web", "fix")), Some(PathBuf::from("/tmp/ah/tasks/web/fix.toml")));
        for (repo, task) in [
            ("web", "../../x"),
            ("web", "/etc/x"),
            ("..", "fix"),
            ("web", "a/b"),
            ("web", ""),
            ("web", "."),
            ("web", "a/"),
        ] {
            assert_eq!(paths.file_for(Layer::Task, &ctx(repo, task)), None, "{repo} {task}");
        }
    }

    #[test]
    fn expand_user_path_maps_dot_asterism_to_the_asterism_home() {
        let paths = ConfigPaths::new("/tmp/ah");
        let user = Some(Path::new("/Users/me"));
        assert_eq!(
            paths.expand_user_path("~/.asterism/worktrees/web", user),
            Some(PathBuf::from("/tmp/ah/worktrees/web"))
        );
        assert_eq!(paths.expand_user_path("~/.asterism", user), Some(PathBuf::from("/tmp/ah")));
        assert_eq!(paths.expand_user_path("~/code/wt", user), Some(PathBuf::from("/Users/me/code/wt")));
        assert_eq!(paths.expand_user_path("/abs/wt", user), Some(PathBuf::from("/abs/wt")));
        assert_eq!(paths.expand_user_path("rel/wt", user), None);
        assert_eq!(paths.expand_user_path("~/x", None), None);
    }
}
