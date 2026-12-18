use globset::{Glob, GlobBuilder, GlobMatcher};

use super::{
    compound::is_compound_command,
    request::PermissionRequest,
    rule::{ApprovalRule, RuleAction},
};

/// ルールが要求に一致するか。不正な glob を含むルールは一致しない（設定の読み込みで警告して捨てている。asterism-config の `rules`）。
pub fn rule_matches(rule: &ApprovalRule, req: &PermissionRequest) -> bool {
    text_glob(&rule.agent).is_some_and(|g| g.is_match(&req.agent))
        && rule.kind.as_ref().is_none_or(|k| k == "*" || k == &req.kind)
        && command_matches(rule, req)
        && paths_match(rule, req)
}

fn command_matches(rule: &ApprovalRule, req: &PermissionRequest) -> bool {
    // allow は、制御記号を含むコマンドには一致しない（command を省いた「種類ごと許可」のルールでも。DESIGN §5）
    if rule.action == RuleAction::Allow && req.command.as_deref().is_some_and(is_compound_command) {
        return false;
    }
    let Some(pattern) = &rule.command else { return true };
    let Some(command) = &req.command else { return false };
    text_glob(pattern).is_some_and(|g| g.is_match(command.trim()))
}

fn paths_match(rule: &ApprovalRule, req: &PermissionRequest) -> bool {
    // allow は、作業フォルダの外のパスに一致しない: `..` を含むもの（`src/../../x` が `src/**` に一致して外へ出るのを防ぐ）と、
    // 絶対パスのまま残ったもの（作業フォルダの外。`**` は絶対パスにも一致するので、ここで除く）と、`~` で始まるもの
    // （エージェントがホームとして開く）。paths を省いた allow も同じ
    let escapes = |path: &String| outside(path);
    if rule.paths.is_empty() {
        return rule.action != RuleAction::Allow || !req.paths.iter().any(escapes);
    }
    let Some(globs) = rule.paths.iter().map(|p| path_glob(p)).collect::<Option<Vec<_>>>() else {
        return false;
    };
    let hit = |path: &String| globs.iter().any(|g| g.is_match(path));
    // deny / ask は、フォルダ自身（`secrets`）への要求にも `secrets/**` を効かせる（中を読む・探すため）。allow は広げない
    let folder = |path: &String| {
        rule.paths.iter().filter_map(|p| p.strip_suffix("/**")).filter_map(path_glob).any(|g| g.is_match(path))
    };
    match rule.action {
        RuleAction::Allow => !req.paths.is_empty() && req.paths.iter().all(|p| hit(p) && !escapes(p)),
        RuleAction::Deny | RuleAction::Ask => req.paths.iter().any(|p| hit(p) || folder(p)),
    }
}

/// 作業フォルダの外を指すパスか（判定の前に作業フォルダからの相対にしてある。残った絶対パス・`~`・`..` は外）
pub fn outside(path: &str) -> bool {
    path.starts_with('/') || path.starts_with('~') || path.split(['/', '\\']).any(|seg| seg == "..")
}

/// エージェント名・リポジトリ名などの glob（`*` は何にでも一致）。不正な glob は何にも一致しない。
pub fn text_matches(pattern: &str, text: &str) -> bool {
    text_glob(pattern).is_some_and(|g| g.is_match(text))
}

/// `*` が `/` も含めて何にでも一致する glob（エージェント名・コマンド用）。
fn text_glob(pattern: &str) -> Option<GlobMatcher> {
    Glob::new(pattern).ok().map(|g| g.compile_matcher())
}

/// `*` は `/` をまたがず、`**` がまたぐ glob（パス用）。
fn path_glob(pattern: &str) -> Option<GlobMatcher> {
    GlobBuilder::new(pattern).literal_separator(true).build().ok().map(|g| g.compile_matcher())
}
