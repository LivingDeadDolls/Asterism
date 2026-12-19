//! Issue の指し方（URL か番号）と、git の origin の URL を読む。I/O なし。

/// GitHub のリポジトリ（`host` と `owner/name`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoId {
    pub host: String,
    /// `owner/name`
    pub name: String,
}

impl RepoId {
    /// gh の `--repo` に渡す形（`HOST/OWNER/REPO`）
    pub fn gh_arg(&self) -> String {
        format!("{}/{}", self.host, self.name)
    }
}

/// 利用者が入れた Issue の指し方。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueRef {
    /// 番号だけ（`123`・`#123`）: プロジェクトの origin のリポジトリの Issue
    Number(u64),
    /// Issue の URL（`https://github.com/owner/repo/issues/123`）
    Url { repo: RepoId, number: u64 },
}

/// Issue の URL か番号を読む。Pull Request の URL と、読めないものは理由を返す。
pub fn parse_issue_ref(input: &str) -> Result<IssueRef, String> {
    let s = input.trim();
    if let Ok(n) = s.trim_start_matches('#').parse::<u64>() {
        return if n > 0 {
            Ok(IssueRef::Number(n))
        } else {
            Err("Issue の番号は 1 以上を指定してください".into())
        };
    }
    let rest = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).ok_or_else(not_issue)?;
    // クエリとフラグメント（`?…`・`#issuecomment-…`）は捨てる
    let path = rest.split(['?', '#']).next().unwrap_or_default().trim_end_matches('/');
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        [host, owner, name, kind, number] if !owner.is_empty() && !name.is_empty() => {
            let number: u64 = number.parse().map_err(|_| not_issue())?;
            match *kind {
                "issues" => Ok(IssueRef::Url {
                    repo: RepoId { host: host.to_string(), name: format!("{owner}/{name}") },
                    number,
                }),
                "pull" => Err("PR の URL です。Issue の URL（…/issues/番号）を入力してください".into()),
                _ => Err(not_issue()),
            }
        }
        _ => Err(not_issue()),
    }
}

fn not_issue() -> String {
    "Issue の URL（https://github.com/owner/repo/issues/123）か番号を入力してください".into()
}

/// 設定に書いたリポジトリ（`owner/name` か `host/owner/name`）を読む。host を省いたら `default_host`
pub fn parse_repo_name(s: &str, default_host: &str) -> Option<RepoId> {
    let parts: Vec<&str> = s.trim().trim_end_matches('/').split('/').collect();
    let (host, owner, name) = match parts.as_slice() {
        [owner, name] => (default_host, *owner, *name),
        [host, owner, name] => (*host, *owner, *name),
        _ => return None,
    };
    (!host.is_empty() && !owner.is_empty() && !name.is_empty())
        .then(|| RepoId { host: host.into(), name: format!("{owner}/{name}") })
}

/// git の remote の URL（`git@github.com:o/r.git`・`https://github.com/o/r.git`・`ssh://git@github.com/o/r`）から
/// リポジトリを読む。読めなければ None。
pub fn parse_remote(url: &str) -> Option<RepoId> {
    let url = url.trim();
    let (host, path) = if let Some(rest) =
        url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).or_else(|| url.strip_prefix("ssh://"))
    {
        let rest = rest.rsplit_once('@').map_or(rest, |(_, r)| r);
        rest.split_once('/')?
    } else {
        // scp の形（user@host:owner/repo）
        let rest = url.rsplit_once('@').map_or(url, |(_, r)| r);
        rest.split_once(':')?
    };
    // ssh://host:22/… のポートは捨てる
    let host = host.split(':').next()?;
    // ~/.ssh/config の別名（git@github-work:o/r）は本当の host ではないので github.com とみなす。
    // shortcut: GHE を別名で指すと github.com の同じ名前のリポジトリを読む。要るようになったら `ssh -G <別名>` の hostname で解く
    let ssh = !url.starts_with("http://") && !url.starts_with("https://");
    let host = if ssh && !host.contains('.') && host != "localhost" { "github.com" } else { host };
    let mut parts = path.trim_end_matches('/').trim_end_matches(".git").split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    (parts.next().is_none() && !host.is_empty() && !owner.is_empty() && !name.is_empty())
        .then(|| RepoId { host: host.into(), name: format!("{owner}/{name}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(host: &str, name: &str) -> RepoId {
        RepoId { host: host.into(), name: name.into() }
    }

    #[test]
    fn numbers_and_issue_urls_are_read_and_pull_requests_are_refused() {
        assert_eq!(parse_issue_ref(" #123 "), Ok(IssueRef::Number(123)));
        assert_eq!(parse_issue_ref("7"), Ok(IssueRef::Number(7)));
        assert_eq!(
            parse_issue_ref("https://github.com/octo/app/issues/42#issuecomment-1"),
            Ok(IssueRef::Url { repo: repo("github.com", "octo/app"), number: 42 })
        );
        assert!(parse_issue_ref("https://github.com/octo/app/pull/5").unwrap_err().contains("PR の URL"));
        assert!(parse_issue_ref("https://github.com/octo/app").is_err());
        assert!(parse_issue_ref("fix login").is_err());
        assert!(parse_issue_ref("0").is_err());
    }

    #[test]
    fn repository_names_with_and_without_a_host() {
        assert_eq!(parse_repo_name("octo/issues", "github.com"), Some(repo("github.com", "octo/issues")));
        assert_eq!(
            parse_repo_name("ghe.example.com/octo/issues", "github.com"),
            Some(repo("ghe.example.com", "octo/issues"))
        );
        assert_eq!(parse_repo_name("octo", "github.com"), None);
    }

    #[test]
    fn remotes_in_https_scp_and_ssh_forms() {
        assert_eq!(parse_remote("git@github.com:octo/app.git"), Some(repo("github.com", "octo/app")));
        assert_eq!(parse_remote("https://github.com/octo/app.git"), Some(repo("github.com", "octo/app")));
        assert_eq!(parse_remote("https://user@github.com/octo/app"), Some(repo("github.com", "octo/app")));
        assert_eq!(
            parse_remote("ssh://git@ghe.example.com:2222/octo/app.git"),
            Some(repo("ghe.example.com", "octo/app"))
        );
        assert_eq!(parse_remote("git@github-work:octo/app.git"), Some(repo("github.com", "octo/app")), "ssh の別名");
        assert_eq!(parse_remote("https://git/octo/app"), Some(repo("git", "octo/app")), "https の短い host はそのまま");
        assert_eq!(parse_remote("/srv/git/app.git"), None);
        assert_eq!(parse_remote("https://github.com/octo"), None);
    }
}
