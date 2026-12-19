//! 設定の値 `keychain:<名前>` が指す、macOS のキーチェーンの項目を読み書きする（`/usr/bin/security`）。
//! 項目は「サービス `asterism`・アカウント `<名前>`」の汎用パスワード。サービスは固定にする
//! （リポジトリの設定から、利用者のほかのキーチェーンの項目を読ませないため）。値はエラー文に入れない。

use std::{
    io::Write,
    process::{Command, Stdio},
};

/// キーチェーンの項目のサービス名
pub const SERVICE: &str = "asterism";
/// 設定の値で、キーチェーンを指す印
pub const PREFIX: &str = "keychain:";
const SECURITY: &str = "/usr/bin/security";

/// 秘密の値を読む口（テストでは偽物を使い、実物のキーチェーンに触らない）。
pub trait SecretSource {
    /// 読めなければ理由（値は入れない）
    fn read(&self, name: &str) -> Result<String, String>;
}

/// 値が `keychain:<名前>` なら読んだ値、ほかはそのまま。読めなければ名前と理由（値は入れない）。
pub fn resolve(value: &str, source: &dyn SecretSource) -> Result<String, String> {
    match value.strip_prefix(PREFIX) {
        Some(name) => source.read(name).map_err(|why| format!("キーチェーンの {name} を読み取れません: {why}")),
        None => Ok(value.to_string()),
    }
}

/// macOS のログインキーチェーン（の検索リスト）。
pub struct Keychain;

/// 名前に使える文字（英数字で始まり、英数字と `._-`）。`security` の引数・`security -i` の 1 行に、引用せずに入れるため
pub fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

impl SecretSource for Keychain {
    fn read(&self, name: &str) -> Result<String, String> {
        if !valid_name(name) {
            return Err("名前に使えるのは英数字と . _ - だけです".into());
        }
        let out = Command::new(SECURITY)
            .args(["find-generic-password", "-s", SERVICE, "-a", name, "-w"])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("security を起動できません: {e}"))?;
        if !out.status.success() {
            // 44 は「項目が無い」。ほかは security の stderr（値は出さない）をそのまま理由にする
            return Err(match out.status.code() {
                Some(44) => format!("キーチェーンに項目がありません（サービス {SERVICE}・アカウント {name}）"),
                _ => String::from_utf8_lossy(&out.stderr).trim().to_string(),
            });
        }
        // shortcut: 印字できない文字（ASCII の外）を含む値は、security が 16 進で出すのでそのまま渡る。要るなら -g の出力を読む
        let mut v = String::from_utf8(out.stdout).map_err(|_| "値が UTF-8 ではありません".to_string())?;
        if v.ends_with('\n') {
            v.pop();
        }
        Ok(v)
    }
}

/// 値を書く（同じ名前があれば置き換える）。値は引数（`ps` で見える）ではなく、`security -i` の標準入力で渡す。
pub fn store(name: &str, value: &str) -> Result<(), String> {
    let line = store_line(name, value)?;
    let mut child = Command::new(SECURITY)
        .arg("-i")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("security を起動できません: {e}"))?;
    child.stdin.take().map(|mut i| i.write_all(line.as_bytes())).transpose().map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    // security -i は失敗しても 0 で終えるので、stderr に何か出たら失敗とみなす
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() && err.is_empty() { Ok(()) } else { Err(err) }
}

/// `security -i` に渡す 1 行。値は二重引用符の中に書く（`"` と `\` は `\` で逃がす）。
fn store_line(name: &str, value: &str) -> Result<String, String> {
    if !valid_name(name) {
        return Err("名前に使えるのは英数字と . _ - だけです".into());
    }
    if value.is_empty() || !value.chars().all(|c| c.is_ascii_graphic() || c == ' ') {
        // 改行は security -i の行の区切り。ASCII の外は読むときに 16 進で返ってくる
        return Err("値には、空でない印字可能な ASCII の 1 行を指定してください".into());
    }
    let quoted = value.replace('\\', "\\\\").replace('"', "\\\"");
    Ok(format!("add-generic-password -U -s {SERVICE} -a {name} -w \"{quoted}\"\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_plain_words() {
        assert!(valid_name("github-token.v2_a"));
        for bad in ["", "a b", "a\"b", "a;b", "名前", "-s", ".x"] {
            assert!(!valid_name(bad), "{bad}");
        }
    }

    #[test]
    fn only_keychain_values_are_read() {
        struct Fake;
        impl SecretSource for Fake {
            fn read(&self, name: &str) -> Result<String, String> {
                if name == "hook" {
                    Ok("https://example.com/s3cret".into())
                } else {
                    Err("項目がありません".into())
                }
            }
        }
        assert_eq!(resolve("https://example.com/a", &Fake).unwrap(), "https://example.com/a");
        assert_eq!(resolve("keychain:hook", &Fake).unwrap(), "https://example.com/s3cret");
        assert_eq!(
            resolve("keychain:nope", &Fake).unwrap_err(),
            "キーチェーンの nope を読み取れません: 項目がありません"
        );
    }

    #[test]
    fn the_value_is_quoted_for_security_i() {
        assert_eq!(
            store_line("t", r#"a"b\c 'd'$x"#).unwrap(),
            "add-generic-password -U -s asterism -a t -w \"a\\\"b\\\\c 'd'$x\"\n"
        );
        assert!(store_line("t", "a\nb").is_err());
        assert!(store_line("t", "").is_err());
        assert!(store_line("t", "é").is_err());
        assert!(store_line("a b", "x").is_err());
    }
}
