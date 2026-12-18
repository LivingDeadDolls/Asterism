use std::process::Command;

/// http・https の URL を既定のブラウザで開く（`open`）。ほかのスキーム（file: や任意のアプリの URL）は開かない
/// （ターミナルの出力は信用できないため）。
pub fn open_url(url: &str) -> Result<(), String> {
    check(url)?;
    let status = Command::new("open").arg(url).status().map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| format!("{url} を開けません"))
}

fn check(url: &str) -> Result<(), String> {
    let lower = url.to_ascii_lowercase();
    let ok = (lower.starts_with("http://") || lower.starts_with("https://"))
        && !url.chars().any(|c| c.is_control() || c == ' ');
    ok.then_some(()).ok_or_else(|| format!("http・https の URL だけを開けます: {url}"))
}

#[cfg(test)]
mod tests {
    use super::check;

    #[test]
    fn only_http_urls() {
        assert!(check("https://example.com/a?b=1").is_ok());
        assert!(check("http://localhost:5173/").is_ok());
        assert!(check("file:///etc/passwd").is_err());
        assert!(check("vscode://x").is_err());
        assert!(check("https://x.dev/\nrm").is_err());
    }
}
