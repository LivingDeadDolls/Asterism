//! 設定プロファイル: グローバル階層のファイルを名前付きで複数持ち、切り替える。
//! 既定（`default`）は `config.toml`、ほかは `profiles/<名前>.toml`。どれを使うかは `profiles.toml` に書く
//! （CLI もアプリなしで同じ結果を出すため、DB ではなく ASTERISM_HOME の下のファイルにする）。

use std::{collections::BTreeMap, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    atomic::{atomic_write, with_lock},
    context::ConfigContext,
    paths::ConfigPaths,
};

pub const DEFAULT_PROFILE: &str = "default";

/// どのプロファイルを使うか（`profiles.toml`）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileChoice {
    /// 今のプロファイル。省略すると default
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<String>,
    /// リポジトリ（ルートの絶対パス）ごとのプロファイル。今のプロファイルより強い
    pub repos: BTreeMap<String, String>,
}

/// プロファイルの名前に使える文字（ファイル名になるので英数字・`-`・`_` だけ）。
pub fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// そのプロファイルのグローバル階層のファイル。
pub fn profile_file(paths: &ConfigPaths, name: &str) -> PathBuf {
    if name == DEFAULT_PROFILE { paths.global() } else { paths.profiles_dir().join(format!("{name}.toml")) }
}

/// プロファイルの一覧（default と、`profiles/` の `*.toml` のうちファイルとして読めるもの。名前の順）。
pub fn list_profiles(paths: &ConfigPaths) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(paths.profiles_dir())
        .map(|dir| {
            dir.flatten()
                .map(|e| e.path())
                // 読めるファイルだけ（先の無いリンクを一覧に出すと、--profile で選べるのに default に書かれる）
                .filter(|p| p.extension().is_some_and(|e| e == "toml") && p.is_file())
                .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
                .filter(|n| valid_name(n) && n != DEFAULT_PROFILE)
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names.insert(0, DEFAULT_PROFILE.into());
    names
}

/// `profiles.toml` を読む。無い・壊れているときは何も選んでいない（default）。
pub fn read_choice(paths: &ConfigPaths) -> ProfileChoice {
    fs::read_to_string(paths.profile_choice()).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
}

/// 書き換えるために読む。無いときだけ空から始め、読めない・壊れているときはエラーにする（今の結び付けを消さないように）
fn read_choice_for_update(paths: &ConfigPaths) -> io::Result<ProfileChoice> {
    match fs::read_to_string(paths.profile_choice()) {
        Ok(t) => toml::from_str(&t).map_err(|e| {
            io::Error::other(format!(
                "{} を読み込めません（修正してから、やり直してください）: {e}",
                paths.profile_choice().display()
            ))
        }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(ProfileChoice::default()),
        Err(e) => Err(e),
    }
}

pub fn write_choice(paths: &ConfigPaths, choice: &ProfileChoice) -> io::Result<()> {
    let text = toml::to_string(choice).map_err(io::Error::other)?;
    atomic_write(&paths.profile_choice(), format!("# 設定プロファイルの選択（Asterism が書きます）\n{text}"))
}

/// 文脈で使うプロファイル。強い順に「指定（CLI の --profile）→ リポジトリの結び付け → 今のプロファイル → default」。
/// ファイルの無いプロファイルは default にする（消したプロファイルを選んだままでも動くように）。
pub fn current_profile(paths: &ConfigPaths, ctx: &ConfigContext) -> String {
    let choice = read_choice(paths);
    let repo = ctx.repo_root.as_ref().and_then(|r| choice.repos.get(&r.to_string_lossy().into_owned()));
    let name = ctx.profile.as_ref().or(repo).or(choice.active.as_ref());
    match name {
        Some(n) if valid_name(n) && (n == DEFAULT_PROFILE || profile_file(paths, n).is_file()) => n.clone(),
        _ => DEFAULT_PROFILE.into(),
    }
}

/// プロファイルのファイルの中身（書き出し・共有用）。無いプロファイルはエラー。
/// default のファイル（config.toml）がまだ無いときは空。ほかの読み取りの失敗（権限・文字コード）はエラーにする（空を成功として渡さない）
pub fn export_profile(paths: &ConfigPaths, name: &str) -> io::Result<String> {
    if !list_profiles(paths).iter().any(|n| n == name) {
        return Err(io::Error::other(format!("プロファイル {name} はありません")));
    }
    let file = profile_file(paths, name);
    match fs::read_to_string(&file) {
        // 空にするのは、ファイルそのものがまだ無いときだけ（先の無いリンクは誤り。空を成功として渡さない）
        Err(e)
            if e.kind() == io::ErrorKind::NotFound
                && name == DEFAULT_PROFILE
                && fs::symlink_metadata(&file).is_err() =>
        {
            Ok(String::new())
        }
        r => r,
    }
}

/// 今のプロファイルを変える。無いプロファイルは選べない。
pub fn use_profile(paths: &ConfigPaths, name: &str) -> io::Result<()> {
    if !list_profiles(paths).iter().any(|n| n == name) {
        return Err(io::Error::other(format!(
            "プロファイル {name} はありません（{} に置いてください）",
            profile_file(paths, name).display()
        )));
    }
    with_lock(&paths.profile_choice(), || {
        let mut choice = read_choice_for_update(paths)?;
        choice.active = (name != DEFAULT_PROFILE).then(|| name.to_string());
        write_choice(paths, &choice)
    })
}

/// リポジトリにプロファイルを結び付ける（None で外す）。
pub fn bind_repo(paths: &ConfigPaths, repo_root: &str, name: Option<&str>) -> io::Result<()> {
    with_lock(&paths.profile_choice(), || {
        let mut choice = read_choice_for_update(paths)?;
        match name {
            Some(n) if list_profiles(paths).iter().any(|x| x == n) => {
                choice.repos.insert(repo_root.to_string(), n.to_string());
            }
            Some(n) => return Err(io::Error::other(format!("プロファイル {n} はありません"))),
            None => {
                choice.repos.remove(repo_root);
            }
        }
        write_choice(paths, &choice)
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn ctx(repo: Option<&str>, profile: Option<&str>) -> ConfigContext {
        ConfigContext { repo_root: repo.map(PathBuf::from), profile: profile.map(String::from), ..Default::default() }
    }

    #[test]
    fn choice_order_is_flag_then_repo_then_active_then_default() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(dir.path());
        assert_eq!(list_profiles(&paths), ["default"]);
        assert_eq!(current_profile(&paths, &ctx(None, None)), "default");

        fs::create_dir_all(paths.profiles_dir()).unwrap();
        for n in ["work", "home"] {
            fs::write(profile_file(&paths, n), "").unwrap();
        }
        fs::write(paths.profiles_dir().join("bad name.toml"), "").unwrap();
        // 先の無いリンクは一覧に出さない（--profile で選べてしまうと、default に書かれる）
        std::os::unix::fs::symlink(dir.path().join("missing.toml"), profile_file(&paths, "gone")).unwrap();
        assert_eq!(list_profiles(&paths), ["default", "home", "work"]);

        use_profile(&paths, "work").unwrap();
        bind_repo(&paths, "/r/oss", Some("home")).unwrap();
        assert_eq!(current_profile(&paths, &ctx(None, None)), "work");
        assert_eq!(current_profile(&paths, &ctx(Some("/r/oss"), None)), "home");
        assert_eq!(current_profile(&paths, &ctx(Some("/r/oss"), Some("default"))), "default");
        assert_eq!(
            paths.file_for(asterism_kernel::layer::Layer::Global, &ctx(None, None)),
            Some(profile_file(&paths, "work"))
        );

        assert!(use_profile(&paths, "nope").is_err(), "無いプロファイルは選べない");
        fs::remove_file(profile_file(&paths, "work")).unwrap();
        assert_eq!(current_profile(&paths, &ctx(None, None)), "default", "消したプロファイルは default に戻る");

        bind_repo(&paths, "/r/oss", None).unwrap();
        use_profile(&paths, "default").unwrap();
        assert_eq!(read_choice(&paths), ProfileChoice::default());
        assert!(Path::new(&paths.profile_choice()).is_file());
    }

    #[test]
    fn export_is_empty_for_an_unwritten_default_and_an_error_when_unreadable() {
        let t = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(t.path());
        assert_eq!(super::export_profile(&paths, DEFAULT_PROFILE).unwrap(), "");
        assert!(super::export_profile(&paths, "nope").is_err());
        fs::create_dir_all(paths.profiles_dir()).unwrap();
        fs::write(profile_file(&paths, "bad"), [0xff, 0xfe]).unwrap();
        assert!(super::export_profile(&paths, "bad").is_err(), "読めない中身を空として渡さない");
        // 先の無いリンクは空にしない
        std::os::unix::fs::symlink(t.path().join("gone.toml"), paths.global()).unwrap();
        assert!(super::export_profile(&paths, "default").is_err(), "先の無いリンクは誤り");
    }

    #[test]
    fn a_broken_choice_file_is_not_rewritten_from_scratch() {
        let t = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::new(t.path());
        fs::create_dir_all(paths.profiles_dir()).unwrap();
        fs::write(profile_file(&paths, "work"), "").unwrap();
        fs::write(paths.profile_choice(), "repos = { broken").unwrap();
        assert!(use_profile(&paths, "work").is_err());
        assert!(bind_repo(&paths, "/r", Some("work")).is_err());
        assert_eq!(fs::read_to_string(paths.profile_choice()).unwrap(), "repos = { broken", "壊れたファイルを消さない");
    }
}
