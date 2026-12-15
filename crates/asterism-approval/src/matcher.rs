use globset::{Glob, GlobBuilder, GlobMatcher};

use super::{
    compound::is_compound_command,
    request::PermissionRequest,
    rule::{ApprovalRule, RuleAction},
};

/// ルールが要求に一致するか。不正な glob を含むルールは一致しない（検証で警告済み）。
pub fn rule_matches(rule: &ApprovalRule, req: &PermissionRequest) -> bool {
    text_glob(&rule.agent).is_some_and(|g| g.is_match(&req.agent))
        && rule.kind.as_ref().is_none_or(|k| k == "*" || k == &req.kind)
        && command_matches(rule, req)
        && paths_match(rule, req)
}

fn command_matches(rule: &ApprovalRule, req: &PermissionRequest) -> bool {
    let Some(pattern) = &rule.command else { return true };
    let Some(command) = &req.command else { return false };
    if rule.action == RuleAction::Allow && is_compound_command(command) {
        return false;
    }
    text_glob(pattern).is_some_and(|g| g.is_match(command.trim()))
}

fn paths_match(rule: &ApprovalRule, req: &PermissionRequest) -> bool {
    if rule.paths.is_empty() {
        return true;
    }
    let Some(globs) = rule.paths.iter().map(|p| path_glob(p)).collect::<Option<Vec<_>>>() else {
        return false;
    };
    let hit = |path: &String| globs.iter().any(|g| g.is_match(path));
    // allow は `..` を含むパスに一致しない（`src/../../x` が `src/**` に一致して外へ出るのを防ぐ）
    let escapes = |path: &String| path.split(['/', '\\']).any(|seg| seg == "..");
    match rule.action {
        RuleAction::Allow => !req.paths.is_empty() && req.paths.iter().all(|p| hit(p) && !escapes(p)),
        RuleAction::Deny | RuleAction::Ask => req.paths.iter().any(hit),
    }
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

/// 設定の検証用。不正な glob を返す。
pub fn invalid_globs(rule: &ApprovalRule) -> Vec<String> {
    let text = std::iter::once(&rule.agent).chain(rule.command.iter()).filter(|p| text_glob(p).is_none());
    let paths = rule.paths.iter().filter(|p| path_glob(p).is_none());
    text.chain(paths).cloned().collect()
}
