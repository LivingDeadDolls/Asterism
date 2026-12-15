use asterism_approval::{decision::Reason, request::PermissionRequest, rule::RuleAction};
use asterism_config::{snapshot::ConfigSnapshot, source::LayerSource};
use asterism_kernel::layer::Layer;

fn layer(layer: Layer, toml: &str) -> LayerSource {
    LayerSource::new(layer, toml.parse().expect("テスト用の TOML"))
}

#[test]
fn later_layers_win_and_provenance_is_recorded() {
    let snap = ConfigSnapshot::build(vec![
        layer(Layer::Global, "[terminal]\nfont_size = 14\n[appearance]\naccent = '#ff0000'"),
        layer(Layer::Repo, "[terminal]\nfont_size = 16"),
    ]);
    assert_eq!(snap.config.terminal.font_size, 16);
    assert_eq!(snap.config.appearance.accent, "#ff0000");
    assert_eq!(snap.provenance["terminal.font_size"], Layer::Repo);
    assert_eq!(snap.provenance["appearance.accent"], Layer::Global);
    assert_eq!(snap.provenance["terminal.scrollback"], Layer::Default);
    assert!(snap.warnings.is_empty());
}

#[test]
fn bad_values_are_dropped_and_the_rest_is_kept() {
    let snap = ConfigSnapshot::build(vec![layer(
        Layer::Global,
        "[terminal]\nfont_size = 'big'\nscrollback = 100\n[nope]\nx = 1\n[appearance]\nfont_size = 15\ntypo = true",
    )]);
    assert_eq!(snap.config.terminal.font_size, 12, "不正な値は既定値に戻る");
    assert_eq!(snap.config.terminal.scrollback, 100, "同じテーブルの正しい値は残る");
    assert_eq!(snap.config.appearance.font_size, 15);
    let paths: Vec<_> = snap.warnings.iter().map(|w| w.path.as_str()).collect();
    assert_eq!(paths, ["appearance.typo", "nope", "terminal.font_size"]);
    assert!(snap.warnings.iter().all(|w| w.layer == Some(Layer::Global)));
}

#[test]
fn keybindings_concatenate_across_layers_and_drop_bad_elements() {
    let defaults = ConfigSnapshot::build(vec![]).config.keybindings.bindings.len();
    let snap = ConfigSnapshot::build(vec![
        layer(
            Layer::Global,
            "[[keybindings.bindings]]\nkey = 'cmd+j'\ncommand = 'panel.openChat'\n[[keybindings.bindings]]\nkey = 1",
        ),
        layer(Layer::Task, "[[keybindings.bindings]]\nkey = 'cmd+k'\ncommand = 'panel.openDiff'"),
    ]);
    let bindings = &snap.config.keybindings.bindings;
    assert_eq!(bindings.len(), defaults + 2);
    assert_eq!(bindings[defaults].key, "cmd+j");
    assert_eq!(bindings[defaults + 1].key, "cmd+k");
    assert_eq!(snap.provenance[&format!("keybindings.bindings[{}]", defaults + 1)], Layer::Task);
    assert_eq!(snap.warnings.len(), 1);
}

#[test]
fn new_agent_profile_and_map_entries_merge() {
    let snap = ConfigSnapshot::build(vec![layer(
        Layer::Repo,
        "[agents.profiles.claude]\ndefault_model = 'opus'\n[agents.profiles.local]\ncommand = 'my-agent'\nargs = ['--acp']",
    )]);
    let profiles = &snap.config.agents.profiles;
    assert_eq!(profiles["claude"].default_model.as_deref(), Some("opus"));
    assert_eq!(profiles["claude"].command, "npx", "上書きしていない項目は残る");
    assert_eq!(profiles["local"].command, "my-agent");
    assert_eq!(profiles.len(), 4);
}

#[test]
fn rules_keep_layers_and_locked_is_only_for_global_deny() {
    let snap = ConfigSnapshot::build(vec![
        layer(Layer::Global, "[[approval.rules]]\ncommand = 'rm -rf*'\naction = 'deny'\nlocked = true"),
        layer(
            Layer::Repo,
            "[[approval.rules]]\ncommand = 'npm *'\naction = 'allow'\nlocked = true\n[[approval.rules]]\naction = 'maybe'",
        ),
        layer(Layer::Task, "[[approval.rules]]\ncommand = '*'\naction = 'allow'"),
    ]);
    assert_eq!(snap.rules.len(), 3);
    assert!(!snap.rules[1].rule.locked, "リポジトリの locked は外される");
    assert_eq!(snap.warnings.len(), 2);

    let rm = PermissionRequest {
        agent: "claude".into(),
        kind: "execute".into(),
        command: Some("rm -rf /".into()),
        paths: vec![],
    };
    let d = snap.decide(&rm);
    assert_eq!((d.action, d.reason), (RuleAction::Deny, Reason::Locked { index: 0 }));
}

#[test]
fn rules_are_not_part_of_the_merged_config() {
    let snap = ConfigSnapshot::build(vec![layer(Layer::Global, "[[approval.rules]]\naction = 'ask'")]);
    assert!(snap.config.approval.rules.is_empty());
    assert!(!snap.provenance.keys().any(|k| k.starts_with("approval.rules")));
}

#[test]
fn menus_and_view_lists_replace_whole_and_drop_bad_elements() {
    let snap = ConfigSnapshot::build(vec![layer(
        Layer::Repo,
        "[layout.right_panel]\nviews = ['scm', 'explorer']\n\
         [[layout.menus.task_context]]\ncommand = 'task.openInNewWindow'\n\
         [[layout.menus.task_context]]\ncommand = '-'\n\
         [[layout.menus.task_context]]\nlabel = 'command が無い'\n\
         [appearance]\ntask_card_meta = ['approval', 'pr']",
    )]);
    use asterism_config::model::{appearance::CardMeta, layout::RightView};
    assert_eq!(snap.config.layout.right_panel.views, [RightView::Scm, RightView::Explorer]);
    let commands: Vec<_> = snap.config.layout.menus.task_context.iter().map(|e| e.command.as_str()).collect();
    assert_eq!(commands, ["task.openInNewWindow", "-"], "壊れた行だけ捨てる");
    assert_eq!(snap.config.appearance.task_card_meta, [CardMeta::Approval], "知らない項目だけ捨てる");
    assert_eq!(snap.config.layout.menus.tab_new.len(), 7, "書かなかったメニューは既定のまま");
    assert_eq!(snap.config.layout.sidebar.width, 260);
}

#[test]
fn user_commands_merge_by_name_across_layers() {
    let snap = ConfigSnapshot::build(vec![
        layer(
            Layer::Global,
            "[terminal.commands.build]\ncommand = 'make'\n[terminal.commands.test]\ncommand = 'make test'",
        ),
        layer(
            Layer::Repo,
            "[terminal.commands.test]\ncommand = 'pnpm test'\ntitle = 'テスト'\n[terminal.commands.broken]\ntitle = 'command が無い'",
        ),
    ]);
    let cmds = &snap.config.terminal.commands;
    assert_eq!(cmds.keys().collect::<Vec<_>>(), ["build", "test"], "壊れたものだけ捨てる");
    assert_eq!(cmds["test"].command, "pnpm test");
    assert_eq!(cmds["test"].title.as_deref(), Some("テスト"));
    assert_eq!(snap.provenance["terminal.commands.build.command"], Layer::Global);
}
