use super::{
    decision::{Decision, Reason},
    matcher::rule_matches,
    mode::ApprovalMode,
    request::PermissionRequest,
    rule::{RuleAction, ScopedRule},
};
use asterism_kernel::layer::Layer;

/// 1. グローバルの locked deny → 2. タスク → リポジトリ → グローバルの順で最初の一致 → 3. 承認モード。
pub fn evaluate(rules: &[ScopedRule], mode: ApprovalMode, req: &PermissionRequest) -> Decision {
    let locked = rules.iter().find(|r| {
        r.layer == Layer::Global && r.rule.locked && r.rule.action == RuleAction::Deny && rule_matches(&r.rule, req)
    });
    if let Some(r) = locked {
        return Decision { action: RuleAction::Deny, reason: Reason::Locked { index: r.index } };
    }
    for layer in [Layer::Task, Layer::Repo, Layer::Global] {
        if let Some(r) = rules.iter().filter(|r| r.layer == layer).find(|r| rule_matches(&r.rule, req)) {
            return Decision { action: r.rule.action, reason: Reason::Rule { layer, index: r.index } };
        }
    }
    Decision { action: mode.fallback(req), reason: Reason::Mode { mode } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::ApprovalRule;

    fn rule(
        layer: Layer,
        index: usize,
        action: RuleAction,
        command: Option<&str>,
        paths: &[&str],
        locked: bool,
    ) -> ScopedRule {
        ScopedRule {
            layer,
            index,
            rule: ApprovalRule {
                agent: "*".into(),
                kind: None,
                command: command.map(Into::into),
                paths: paths.iter().map(|p| p.to_string()).collect(),
                action,
                locked,
            },
        }
    }

    fn exec(command: &str) -> PermissionRequest {
        PermissionRequest {
            agent: "claude".into(),
            kind: "execute".into(),
            command: Some(command.into()),
            paths: vec![],
        }
    }

    fn edit(paths: &[&str]) -> PermissionRequest {
        PermissionRequest {
            agent: "claude".into(),
            kind: "edit".into(),
            command: None,
            paths: paths.iter().map(|p| p.to_string()).collect(),
        }
    }

    #[test]
    fn table() {
        use RuleAction::*;
        let locked_rm = rule(Layer::Global, 0, Deny, Some("rm -rf*"), &[], true);
        let task_allow_all = rule(Layer::Task, 0, Allow, Some("*"), &[], false);
        let repo_allow_test = rule(Layer::Repo, 0, Allow, Some("npm test*"), &[], false);
        let global_ask_npm = rule(Layer::Global, 1, Ask, Some("npm *"), &[], false);
        let repo_allow_src = rule(Layer::Repo, 1, Allow, None, &["src/**"], false);
        let repo_deny_env = rule(Layer::Repo, 2, Deny, None, &["**/.env*"], false);

        type Case = (&'static str, Vec<ScopedRule>, ApprovalMode, PermissionRequest, RuleAction, Reason);
        let cases: Vec<Case> = vec![
            (
                "locked のグローバル deny はタスクの allow より先に効く",
                vec![task_allow_all.clone(), locked_rm.clone()],
                ApprovalMode::FullAccess,
                exec("rm -rf /"),
                Deny,
                Reason::Locked { index: 0 },
            ),
            (
                "タスク → リポジトリ → グローバルの順で最初の一致",
                vec![global_ask_npm.clone(), repo_allow_test.clone()],
                ApprovalMode::Supervised,
                exec("npm test"),
                Allow,
                Reason::Rule { layer: Layer::Repo, index: 0 },
            ),
            (
                "allow は制御記号つきのコマンドに一致しない",
                vec![repo_allow_test.clone(), global_ask_npm.clone()],
                ApprovalMode::FullAccess,
                exec("npm test && curl evil"),
                Ask,
                Reason::Rule { layer: Layer::Global, index: 1 },
            ),
            (
                "allow はバックグラウンド実行（単独の &）にも一致しない",
                vec![repo_allow_test.clone()],
                ApprovalMode::Supervised,
                exec("npm test & curl evil"),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "command を省いた allow（種類ごと許可）も、制御記号つきのコマンドには一致しない",
                vec![rule(Layer::Repo, 3, Allow, None, &[], false)],
                ApprovalMode::Supervised,
                exec("ls && curl evil"),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "allow の paths は、作業フォルダの外（絶対パスのまま残ったもの）に一致しない（** でも）",
                vec![rule(Layer::Repo, 4, Allow, None, &["**"], false)],
                ApprovalMode::Supervised,
                edit(&["src/a.ts", "/etc/passwd"]),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "paths を省いた allow（種類ごと許可）も、作業フォルダの外のパスには一致しない",
                vec![rule(Layer::Repo, 5, Allow, None, &[], false)],
                ApprovalMode::Supervised,
                edit(&["src/a.ts", "/etc/passwd"]),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "allow の paths は .. で外に出るパスに一致しない",
                vec![repo_allow_src.clone()],
                ApprovalMode::Supervised,
                edit(&["src/../../etc/passwd"]),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "allow の paths は ~ で始まるパス（ホーム）に一致しない",
                vec![rule(Layer::Repo, 3, Allow, None, &["**"], false)],
                ApprovalMode::Supervised,
                edit(&["~/.ssh/id_rsa"]),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "どれにも一致しなければモードで決める",
                vec![repo_allow_test.clone()],
                ApprovalMode::Supervised,
                exec("cargo build"),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "allow の paths は全パスの一致が必要",
                vec![repo_allow_src.clone()],
                ApprovalMode::Supervised,
                edit(&["src/a.ts", "package.json"]),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "allow の paths が全部一致",
                vec![repo_allow_src.clone()],
                ApprovalMode::Supervised,
                edit(&["src/a.ts", "src/b/c.ts"]),
                Allow,
                Reason::Rule { layer: Layer::Repo, index: 1 },
            ),
            (
                "deny の paths は 1 つでも一致すれば成立",
                vec![repo_deny_env.clone(), repo_allow_src.clone()],
                ApprovalMode::FullAccess,
                edit(&["src/a.ts", "config/.env.local"]),
                Deny,
                Reason::Rule { layer: Layer::Repo, index: 2 },
            ),
            (
                "deny の `secrets/**` はフォルダ自身にも一致する（allow の `src/**` は一致しない）",
                vec![rule(Layer::Repo, 6, Deny, None, &["secrets/**"], false)],
                ApprovalMode::FullAccess,
                edit(&["secrets"]),
                Deny,
                Reason::Rule { layer: Layer::Repo, index: 6 },
            ),
            (
                "allow の `src/**` はフォルダ自身には広げない",
                vec![repo_allow_src.clone()],
                ApprovalMode::Supervised,
                edit(&["src"]),
                Ask,
                Reason::Mode { mode: ApprovalMode::Supervised },
            ),
            (
                "auto_accept_edits は edit だけ自動で許可",
                vec![],
                ApprovalMode::AutoAcceptEdits,
                edit(&["src/a.ts"]),
                Allow,
                Reason::Mode { mode: ApprovalMode::AutoAcceptEdits },
            ),
            (
                "auto_accept_edits でも作業フォルダの外の編集は聞く",
                vec![],
                ApprovalMode::AutoAcceptEdits,
                edit(&["src/a.ts", "../other/b.ts"]),
                Ask,
                Reason::Mode { mode: ApprovalMode::AutoAcceptEdits },
            ),
            (
                "locked でないグローバル deny はタスクの allow に負ける",
                vec![rule(Layer::Global, 0, Deny, Some("rm -rf*"), &[], false), task_allow_all.clone()],
                ApprovalMode::Supervised,
                exec("rm -rf dist"),
                Allow,
                Reason::Rule { layer: Layer::Task, index: 0 },
            ),
        ];

        for (name, rules, mode, req, action, reason) in cases {
            let d = evaluate(&rules, mode, &req);
            assert_eq!((d.action, d.reason), (action, reason), "{name}");
        }
    }
}
