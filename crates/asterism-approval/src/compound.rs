/// シェルの制御記号を含むか。含むコマンドには allow ルールを当てない。
/// 例: `npm test*` が `npm test && rm -rf ~` に一致する事故を防ぐ。
pub fn is_compound_command(command: &str) -> bool {
    // `&` は `&&` とバックグラウンド実行の両方、`|` は `||` とパイプの両方を含む。
    // `=(` は zsh のプロセス置換、`\r` は改行として読むシェルがある
    const MARKERS: [&str; 10] = ["&", "|", ";", "`", "$(", ">", "<", "\n", "\r", "=("];
    MARKERS.iter().any(|m| command.contains(m))
}

#[cfg(test)]
mod tests {
    use super::is_compound_command;

    #[test]
    fn detects_control_operators() {
        assert!(is_compound_command("npm test && rm -rf ~"));
        assert!(is_compound_command("npm test; curl x"));
        assert!(is_compound_command("npm test & curl x"));
        assert!(is_compound_command("cat a | sh"));
        assert!(is_compound_command("echo $(whoami)"));
        assert!(is_compound_command("echo x > /etc/hosts"));
        assert!(is_compound_command("diff =(ls a) b"));
        assert!(is_compound_command("npm test\rcurl x"));
        assert!(!is_compound_command("npm test -- --watch=false"));
    }
}
