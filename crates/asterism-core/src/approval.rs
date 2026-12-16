//! 設定の承認ルール（asterism-config の型）を、判定の型（asterism-approval）に詰め替えて判定する（K3 の案 A）。
//! 詰め替えは分解して書くので、どちらかの型に項目や種類が増えるとコンパイルが通らない。判定そのものは asterism-approval。

use asterism_approval::{
    decision::Decision,
    evaluate::evaluate,
    mode::ApprovalMode,
    request::PermissionRequest,
    rule::{ApprovalRule, RuleAction, ScopedRule},
};
use asterism_config::{model::approval as config, rules, snapshot::ConfigSnapshot};

/// 設定の文脈（スナップショット）で、権限の要求に答える。
pub fn decide(snapshot: &ConfigSnapshot, req: &PermissionRequest) -> Decision {
    let rules: Vec<ScopedRule> = snapshot.rules.iter().map(scoped_rule).collect();
    evaluate(&rules, mode(snapshot.config.approval.mode), req)
}

fn scoped_rule(r: &rules::ScopedRule) -> ScopedRule {
    let rules::ScopedRule { layer, index, rule } = r;
    ScopedRule { layer: *layer, index: *index, rule: rule_of(rule) }
}

fn rule_of(r: &config::ApprovalRule) -> ApprovalRule {
    let config::ApprovalRule { agent, kind, command, paths, action, locked } = r.clone();
    ApprovalRule { agent, kind, command, paths, action: action_of(action), locked }
}

fn action_of(a: config::RuleAction) -> RuleAction {
    match a {
        config::RuleAction::Allow => RuleAction::Allow,
        config::RuleAction::Deny => RuleAction::Deny,
        config::RuleAction::Ask => RuleAction::Ask,
    }
}

fn mode(m: config::ApprovalMode) -> ApprovalMode {
    match m {
        config::ApprovalMode::Supervised => ApprovalMode::Supervised,
        config::ApprovalMode::AutoAcceptEdits => ApprovalMode::AutoAcceptEdits,
        config::ApprovalMode::FullAccess => ApprovalMode::FullAccess,
    }
}
