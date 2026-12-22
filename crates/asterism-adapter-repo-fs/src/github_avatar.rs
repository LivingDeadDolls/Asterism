//! git の remote が GitHub のとき、持ち主のアバター画像の URL（Orca と同じやり方）。画像は画面が読む（ここでは通信しない）。

use std::{path::Path, process::Command};

/// `owner/repo`（GitHub のものだけ）。
#[derive(Debug, PartialEq)]
struct Slug {
    owner: String,
    repo: String,
}

/// origin と upstream から決める: フォークなら upstream の持ち主。名前を変えたフォークは自分（origin）のまま。
pub fn github_avatar(root: &Path) -> Option<String> {
    let url = |remote: &str| {
        let out = Command::new("git").arg("-C").arg(root).args(["remote", "get-url", remote]).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let origin = url("origin").and_then(|u| parse(&u));
    let upstream = url("upstream").and_then(|u| parse(&u));
    let slug = match (origin, upstream) {
        (Some(o), Some(u)) if !o.repo.eq_ignore_ascii_case(&u.repo) => o,
        (o, u) => u.or(o)?,
    };
    Some(format!("https://github.com/{}.png?size=64", slug.owner))
}

/// `git@github.com:owner/repo.git`・`https://github.com/owner/repo`・`ssh://git@github.com/owner/repo.git` を読む。
fn parse(url: &str) -> Option<Slug> {
    let rest = match url.strip_prefix("git@github.com:") {
        Some(r) => r,
        None => {
            let (host, path) = url.split_once("://")?.1.split_once('/')?;
            // `git@github.com`（ssh://）のユーザー名は外して、ホストが github.com のものだけ
            if host.rsplit('@').next()? != "github.com" {
                return None;
            }
            path
        }
    };
    let mut parts = rest.trim_end_matches('/').trim_end_matches(".git").split('/');
    let (owner, repo) = (parts.next()?, parts.next()?);
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (ok(owner) && ok(repo) && parts.next().is_none()).then(|| Slug { owner: owner.into(), repo: repo.into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slug(owner: &str, repo: &str) -> Option<Slug> {
        Some(Slug { owner: owner.into(), repo: repo.into() })
    }

    #[test]
    fn reads_github_urls_only() {
        assert_eq!(parse("git@github.com:acme/web-app.git"), slug("acme", "web-app"));
        assert_eq!(parse("https://github.com/acme/web-app"), slug("acme", "web-app"));
        assert_eq!(parse("ssh://git@github.com/acme/web-app.git"), slug("acme", "web-app"));
        assert_eq!(parse("https://gitlab.com/acme/web-app.git"), None);
        assert_eq!(parse("https://github.com/acme"), None);
        assert_eq!(parse("https://github.com/acme/web-app/tree/main"), None);
    }

    #[test]
    fn forks_use_upstream_unless_renamed() {
        let dir = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            assert!(Command::new("git").arg("-C").arg(dir.path()).args(args).status().unwrap().success())
        };
        git(&["init", "-q"]);
        assert_eq!(github_avatar(dir.path()), None, "remote が無い");
        git(&["remote", "add", "origin", "git@github.com:me/web-app.git"]);
        assert_eq!(github_avatar(dir.path()).as_deref(), Some("https://github.com/me.png?size=64"));
        git(&["remote", "add", "upstream", "https://github.com/acme/web-app.git"]);
        assert_eq!(github_avatar(dir.path()).as_deref(), Some("https://github.com/acme.png?size=64"), "フォーク");
        git(&["remote", "set-url", "upstream", "https://github.com/acme/other.git"]);
        assert_eq!(
            github_avatar(dir.path()).as_deref(),
            Some("https://github.com/me.png?size=64"),
            "名前を変えたフォーク"
        );
    }
}
