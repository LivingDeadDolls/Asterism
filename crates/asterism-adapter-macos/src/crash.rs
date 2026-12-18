//! クラッシュの手元保存（外へは送らない）。Asterism のホームの `crashes/` に、日時のファイル名で 1 件 1 ファイルを書く。
//! 中身は出どころ・版・OS・メッセージ・バックトレースだけ（秘密やファイルの中身を入れないよう、メッセージは短く切る）。

use std::{
    backtrace::Backtrace,
    fs,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

/// メッセージの上限（文字数）。panic のメッセージに値が整形されて入ることがあるので、長いものは切る
const MESSAGE_MAX: usize = 1000;
/// バックトレース・スタックの上限（文字数）
const TRACE_MAX: usize = 32 * 1024;

/// Asterism のホームの下の置き場所
pub fn dir(home: &Path) -> PathBuf {
    home.join("crashes")
}

/// 1 件のクラッシュ。
pub struct Crash<'a> {
    /// 出どころ（`rust`・`ui`）。ファイル名の末尾にもなる
    pub origin: &'a str,
    pub version: &'a str,
    pub message: &'a str,
    pub trace: &'a str,
}

/// `dir` に書き、書いたファイルを返す。同じ秒に 2 件あれば日時の後に `_2` を付ける（名前の順が書いた順になるように）。
pub fn save(dir: &Path, crash: &Crash, now: SystemTime) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let origin: String = crash.origin.chars().filter(char::is_ascii_alphanumeric).take(16).collect();
    let stamp = stamp(now);
    let body = format!(
        "origin: {origin}\nversion: {}\nos: {} {}\ntime: {stamp}\n\nmessage:\n{}\n\ntrace:\n{}\n",
        crash.version,
        std::env::consts::OS,
        std::env::consts::ARCH,
        cut(crash.message, MESSAGE_MAX),
        cut(crash.trace, TRACE_MAX),
    );
    for n in 1.. {
        let suffix = if n == 1 { String::new() } else { format!("_{n}") };
        let file = dir.join(format!("{stamp}{suffix}-{origin}.txt"));
        match fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&file) {
            Ok(mut f) => return f.write_all(body.as_bytes()).map(|()| file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

/// 書いたクラッシュのファイル名（古い順。名前が日時で始まるので、名前の順が時刻の順）。フォルダが無ければ空。
pub fn list(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".txt"))
        .collect();
    names.sort();
    names
}

/// フォルダを Finder で開く（無ければ作る）。
pub fn reveal(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let status = Command::new("open").arg(dir).status().map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| format!("{} を開けません", dir.display()))
}

/// Rust の panic を `dir` に書く hook を付ける（前の hook も呼ぶので、標準エラーへの出力はそのまま）。
pub fn install_panic_hook(dir: PathBuf, version: &'static str) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let text =
            payload.downcast_ref::<&str>().copied().or_else(|| payload.downcast_ref::<String>().map(String::as_str));
        let at = info.location().map(|l| format!(" ({}:{})", l.file(), l.line())).unwrap_or_default();
        let message = format!("{}{at}", text.unwrap_or("(panic)"));
        let trace = Backtrace::force_capture().to_string();
        let crash = Crash { origin: "rust", version, message: &message, trace: &trace };
        if let Err(e) = save(&dir, &crash, SystemTime::now()) {
            eprintln!("asterism: クラッシュを書けません: {e}");
        }
        previous(info);
    }));
}

fn cut(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((i, _)) => format!("{}…（以下略）", &text[..i]),
        None => text.to_string(),
    }
}

/// UTC の日時（ファイル名に使える形: `2026-12-18T09-05-03Z`）
fn stamp(now: SystemTime) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (y, m, d) = civil(days as i64);
    format!("{y:04}-{m:02}-{d:02}T{:02}-{:02}-{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

/// 1970-01-01 からの日数を年月日に（H. Hinnant の civil_from_days）
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn stamp_is_utc_date_time() {
        assert_eq!(stamp(UNIX_EPOCH), "1970-01-01T00-00-00Z");
        // 2024-02-29 12:34:56 UTC（うるう日）
        assert_eq!(stamp(UNIX_EPOCH + Duration::from_secs(1_709_210_096)), "2024-02-29T12-34-56Z");
        assert_eq!(stamp(UNIX_EPOCH + Duration::from_secs(1_798_761_599)), "2026-12-31T23-59-59Z");
    }

    #[test]
    fn save_writes_one_file_per_crash_and_lists_in_time_order() {
        let dir = tempfile::tempdir().unwrap();
        let crashes = dir.path().join("crashes");
        let t = UNIX_EPOCH + Duration::from_secs(1_709_210_096);
        let long = "x".repeat(MESSAGE_MAX + 10);
        let crash = Crash { origin: "rust", version: "0.1.0", message: &long, trace: "frame 0" };
        let a = save(&crashes, &crash, t).unwrap();
        let b = save(&crashes, &Crash { origin: "u/i", ..crash }, t).unwrap();
        let c = save(&crashes, &Crash { origin: "rust", version: "0.1.0", message: "m", trace: "" }, t).unwrap();
        assert_eq!(a.file_name().unwrap(), "2024-02-29T12-34-56Z-rust.txt");
        assert_eq!(b.file_name().unwrap(), "2024-02-29T12-34-56Z-ui.txt", "名前に使えない文字は落とす");
        assert_eq!(c.file_name().unwrap(), "2024-02-29T12-34-56Z_2-rust.txt", "同じ秒でも上書きしない");
        let body = fs::read_to_string(&a).unwrap();
        assert!(body.contains("version: 0.1.0") && body.contains("frame 0") && body.contains("（以下略）"));
        assert!(!body.contains(&long), "長いメッセージは切る");
        assert_eq!(list(&crashes).len(), 3);
        assert!(list(&dir.path().join("none")).is_empty());
    }
}
