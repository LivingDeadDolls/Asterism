use asterism_approval::{
    decision::Reason,
    mode::ApprovalMode,
    request::PermissionRequest,
    rule::{ApprovalRule, RuleAction},
};
use asterism_config::{model::approval as config, snapshot::ConfigSnapshot, source::LayerSource};
use asterism_core::approval::decide;
use asterism_kernel::layer::Layer;
use schemars::schema_for;

fn layer(layer: Layer, toml: &str) -> LayerSource {
    LayerSource::new(layer, toml.parse().expect("テスト用の TOML"))
}

fn exec(command: &str) -> PermissionRequest {
    PermissionRequest { agent: "claude".into(), kind: "execute".into(), command: Some(command.into()), paths: vec![] }
}

#[test]
fn locked_deny_wins_then_task_repo_global_then_the_mode() {
    let snap = ConfigSnapshot::build(vec![
        layer(
            Layer::Global,
            "[approval]\nmode = 'full_access'\n[[approval.rules]]\ncommand = 'rm -rf*'\naction = 'deny'\nlocked = true",
        ),
        layer(Layer::Repo, "[[approval.rules]]\ncommand = 'npm *'\naction = 'ask'"),
        layer(Layer::Task, "[[approval.rules]]\ncommand = '*'\naction = 'allow'"),
    ]);
    let d = decide(&snap, &exec("rm -rf /"));
    assert_eq!((d.action, d.reason), (RuleAction::Deny, Reason::Locked { index: 0 }));
    let d = decide(&snap, &exec("npm test"));
    assert_eq!((d.action, d.reason), (RuleAction::Allow, Reason::Rule { layer: Layer::Task, index: 0 }));

    let mode_only = ConfigSnapshot::build(vec![layer(Layer::Global, "[approval]\nmode = 'auto_accept_edits'")]);
    let edit = PermissionRequest { agent: "claude".into(), kind: "edit".into(), command: None, paths: vec![] };
    let d = decide(&mode_only, &edit);
    assert_eq!((d.action, d.reason), (RuleAction::Allow, Reason::Mode { mode: ApprovalMode::AutoAcceptEdits }));
}

/// 設定の型と判定の型は同じ形のまま（設定ファイルの書き方 = 判定が受け取る形）。ずれたらここで落ちる。
/// 項目の名前（title）は設定画面に出すためのもので、設定の型だけに付けるので比べない
#[test]
fn config_and_approval_types_have_the_same_schema() {
    fn untitled(v: serde_json::Value) -> serde_json::Value {
        match v {
            serde_json::Value::Object(m) => {
                m.into_iter().filter(|(k, v)| !(k == "title" && v.is_string())).map(|(k, v)| (k, untitled(v))).collect()
            }
            serde_json::Value::Array(a) => a.into_iter().map(untitled).collect(),
            v => v,
        }
    }
    let json = |s: schemars::Schema| untitled(serde_json::to_value(s).unwrap());
    assert_eq!(json(schema_for!(config::ApprovalRule)), json(schema_for!(ApprovalRule)));
    assert_eq!(json(schema_for!(config::ApprovalMode)), json(schema_for!(ApprovalMode)));
    assert_eq!(json(schema_for!(config::RuleAction)), json(schema_for!(RuleAction)));
}
