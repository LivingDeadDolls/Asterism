//! `secret exec`・`secret set`: 設定の値 `keychain:<名前>` を、macOS のキーチェーンから読む・書く。
//! 読んだ値は、起動するプログラムの環境変数にだけ入れる（画面・ファイル・エラー文には出さない）。

use std::{io::BufRead, os::unix::process::CommandExt, process::Command};

use asterism_adapter_macos::keychain::{self, Keychain, PREFIX, SecretSource};

use crate::exit;

/// 環境変数の `keychain:<名前>` を読んで入れ替え、プログラムに置き換わる（exec）。読めなければ、変数と名前と理由を出して 1 で終える。
pub fn exec(program: &str, args: &[String]) -> i32 {
    let vars = std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)));
    let resolved = match resolve(vars, &Keychain) {
        Ok(r) => r,
        Err(errors) => {
            for e in errors {
                eprintln!("asterism: {e}");
            }
            return exit::FAILED;
        }
    };
    let e = Command::new(program).args(args).envs(resolved).exec();
    eprintln!("asterism: {program} を起動できません: {e}");
    exit::FAILED
}

/// 値が `keychain:<名前>` の環境変数を、読んだ値にしたもの（ほかの変数は含めない）。読めなかったものは「変数・名前・理由」の文。
fn resolve(
    vars: impl IntoIterator<Item = (String, String)>,
    source: &dyn SecretSource,
) -> Result<Vec<(String, String)>, Vec<String>> {
    let (mut ok, mut errors) = (vec![], vec![]);
    for (key, value) in vars {
        let Some(name) = value.strip_prefix(PREFIX) else { continue };
        match source.read(name) {
            Ok(v) => ok.push((key, v)),
            Err(why) => errors.push(format!("環境変数 {key} のキーチェーンの値（{name}）を読み取れません: {why}")),
        }
    }
    if errors.is_empty() { Ok(ok) } else { Err(errors) }
}

/// 標準入力の 1 行目を値として書く。端末から打つときは、打った文字を画面に出さない。
pub fn set(name: &str) -> i32 {
    let echo_off = EchoOff::new();
    if echo_off.is_some() {
        eprint!("{name} の値（入力は表示されません）: ");
    }
    let mut line = String::new();
    let read = std::io::stdin().lock().read_line(&mut line);
    drop(echo_off);
    if let Err(e) = read {
        eprintln!("asterism: 標準入力を読み取れません: {e}");
        return exit::FAILED;
    }
    let value = line.strip_suffix('\n').unwrap_or(&line);
    let value = value.strip_suffix('\r').unwrap_or(value);
    match keychain::store(name, value) {
        Ok(()) => {
            println!(
                "キーチェーンに保存しました（サービス {}・アカウント {name}）。設定では keychain:{name} と書きます",
                keychain::SERVICE
            );
            exit::OK
        }
        Err(why) => {
            eprintln!("asterism: キーチェーンの {name} に保存できません: {why}");
            exit::FAILED
        }
    }
}

/// 端末の入力の表示を止めておく（落としたら戻す）。標準入力が端末でなければ None。
struct EchoOff(libc::termios);

impl EchoOff {
    fn new() -> Option<Self> {
        // SAFETY: 標準入力の端末の設定を読んで、表示の印だけを外して書く
        unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            if libc::isatty(0) != 1 || libc::tcgetattr(0, &mut t) != 0 {
                return None;
            }
            let old = t;
            t.c_lflag &= !libc::ECHO;
            (libc::tcsetattr(0, libc::TCSANOW, &t) == 0).then_some(Self(old))
        }
    }
}

impl Drop for EchoOff {
    fn drop(&mut self) {
        // SAFETY: new で読んだ設定に戻す
        unsafe {
            libc::tcsetattr(0, libc::TCSANOW, &self.0);
        }
        eprintln!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake;
    impl SecretSource for Fake {
        fn read(&self, name: &str) -> Result<String, String> {
            if name == "gh" { Ok("s3cret".into()) } else { Err("項目がありません".into()) }
        }
    }

    fn vars(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn only_keychain_values_are_replaced() {
        let out = resolve(vars(&[("PATH", "/bin"), ("TOKEN", "keychain:gh"), ("X", "keychain")]), &Fake).unwrap();
        assert_eq!(out, vars(&[("TOKEN", "s3cret")]));
    }

    #[test]
    fn every_unreadable_name_is_reported_without_values() {
        let err =
            resolve(vars(&[("A", "keychain:gh"), ("B", "keychain:nope"), ("C", "keychain:")]), &Fake).unwrap_err();
        assert_eq!(err.len(), 2);
        assert!(err[0].contains("B") && err[0].contains("nope") && err[0].contains("項目がありません"), "{err:?}");
        assert!(err.iter().all(|e| !e.contains("s3cret")));
    }
}
