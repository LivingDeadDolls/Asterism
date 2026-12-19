//! Preview タブ（DESIGN §2「Preview」。Tauri の unstable の子 WebView を、呼んだウィンドウの中に重ねる）。
//! 開けるのは手元の開発サーバー（localhost・127.0.0.1 の http・https）だけ。Asterism 自身の開発サーバー（1420）は開かない
//! （アプリと同じ出どころになり、プレビューのページから Tauri の IPC を呼べてしまうため）。

use tauri::{LogicalPosition, LogicalSize, Manager, Url, WebviewBuilder, WebviewUrl, Window};

/// Asterism 自身の開発サーバーのポート（tauri.conf.json の devUrl）
const OWN_DEV_PORT: u16 = 1420;

/// 開いてよい URL か（手元の http・https だけ）。
pub(crate) fn allowed(url: &str) -> Result<Url, String> {
    let u = Url::parse(url).map_err(|e| format!("URL を読み取れません: {e}"))?;
    if !matches!(u.scheme(), "http" | "https") {
        return Err(format!("Preview で開けるのは http・https の URL だけです: {url}"));
    }
    if !matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")) {
        return Err(format!("Preview で開けるのはローカルの開発サーバー（localhost・127.0.0.1）だけです: {url}"));
    }
    if u.port_or_known_default() == Some(OWN_DEV_PORT) {
        return Err(format!("Asterism 自身の開発サーバー（{OWN_DEV_PORT}）は開けません"));
    }
    Ok(u)
}

/// Preview の中で移ってよいか（リンク・リダイレクト・フォームの送信。WebKit は iframe の読み込みもここに通す）。
/// about・blob は開いたページの中で作るもの（出どころはそのページのまま）なので通す。
/// shortcut: 開発中のページの中の外部の iframe（地図・動画の埋め込みなど）も止まる。困る声があれば、メインフレームだけを見る方法を探す
fn navigable(url: &Url) -> bool {
    matches!(url.scheme(), "about" | "blob") || allowed(url.as_str()).is_ok()
}

/// 子 WebView を出す（無ければ作る。あれば URL・場所・大きさを合わせて見せる）。場所はウィンドウの中の論理ピクセル。
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn preview_show(
    window: Window,
    label: String,
    url: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    navigate: Option<bool>,
) -> Result<(), String> {
    let url = allowed(&url)?;
    let (pos, size) = (LogicalPosition::new(x, y), LogicalSize::new(width.max(1.0), height.max(1.0)));
    match window.app_handle().get_webview(&label) {
        Some(w) => {
            // 移るのは、頼まれた URL が前に頼まれたものから変わったときと、利用者が「開く」を押したとき（navigate）だけ
            // （今表示している URL とは比べない。比べると、Preview の中でリンクを押した・リダイレクトされた後、
            // 置き直すたびに最初の URL へ戻してしまう）
            let changed = requested().insert(label.clone(), url.to_string()).as_deref() != Some(url.as_str());
            if changed || navigate.unwrap_or(false) {
                w.navigate(url).map_err(|e| e.to_string())?;
            }
            w.set_position(pos).map_err(|e| e.to_string())?;
            w.set_size(size).map_err(|e| e.to_string())?;
            w.show().map_err(|e| e.to_string())
        }
        None => {
            requested().insert(label.clone(), url.to_string());
            window
                // 最初の URL だけでなく、ページの中で移るときも同じ制限で確かめる
                .add_child(WebviewBuilder::new(&label, WebviewUrl::External(url)).on_navigation(navigable), pos, size)
                .map(drop)
                .map_err(|e| e.to_string())
        }
    }
}

/// 子 WebView ごとの、最後に頼まれた URL
fn requested() -> std::sync::MutexGuard<'static, std::collections::HashMap<String, String>> {
    static REQUESTED: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, String>>> =
        std::sync::LazyLock::new(Default::default);
    REQUESTED.lock().unwrap_or_else(|e| e.into_inner())
}

/// 隠す（タブを切り替えた・ダイアログを開いたとき）。無ければ何もしない。
#[tauri::command]
pub fn preview_hide(window: Window, label: String) -> Result<(), String> {
    match window.app_handle().get_webview(&label) {
        Some(w) => w.hide().map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

/// 閉じる（タブを閉じたとき）。無ければ何もしない。
#[tauri::command]
pub fn preview_close(window: Window, label: String) -> Result<(), String> {
    requested().remove(&label);
    match window.app_handle().get_webview(&label) {
        Some(w) => w.close().map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::{allowed, navigable};

    #[test]
    fn links_and_redirects_inside_the_preview_follow_the_same_rule() {
        let ok = |u: &str| navigable(&u.parse().unwrap());
        assert!(ok("http://localhost:3000/next"));
        assert!(!ok("http://localhost:1420/"), "Asterism 自身へは移らない（IPC を呼べてしまう）");
        assert!(!ok("https://example.com/"));
        assert!(!ok("file:///etc/passwd"));
        assert!(ok("about:blank"), "ページの中の空の iframe");
        assert!(ok("blob:http://localhost:3000/0a1b"));
    }

    #[test]
    fn only_local_dev_servers_other_than_asterism_itself() {
        assert!(allowed("http://localhost:3000/").is_ok());
        assert!(allowed("http://127.0.0.1:5173/app?x=1").is_ok());
        assert!(allowed("http://localhost:1420/").is_err(), "Asterism 自身");
        assert!(allowed("https://example.com/").is_err());
        assert!(allowed("file:///etc/passwd").is_err());
        assert!(allowed("javascript:alert(1)").is_err());
        assert!(allowed("http://localhost.example.com:3000/").is_err());
    }
}
