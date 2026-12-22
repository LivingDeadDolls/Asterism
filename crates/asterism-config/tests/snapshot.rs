use asterism_config::model::approval::{ApprovalMode, RuleAction};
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
fn a_bad_value_falls_back_to_the_lower_layer_not_the_default() {
    let global = || layer(Layer::Global, "[terminal]\nfont_size = 14\nscrollback = 500");
    let snap = ConfigSnapshot::build(vec![global(), layer(Layer::Task, "[terminal]\nfont_size = 'big'")]);
    assert_eq!(snap.config.terminal.font_size, 14, "下の階層の正しい値に戻る");
    assert_eq!(snap.provenance["terminal.font_size"], Layer::Global);
    let warned: Vec<_> = snap.warnings.iter().map(|w| (w.layer, w.path.as_str())).collect();
    assert_eq!(warned, [(Some(Layer::Task), "terminal.font_size")]);

    let snap = ConfigSnapshot::build(vec![global(), layer(Layer::Repo, "terminal = []")]);
    assert_eq!(snap.config.terminal.scrollback, 500, "表のところの配列は警告にして、下の階層の表を残す");
    let warned: Vec<_> = snap.warnings.iter().map(|w| (w.layer, w.path.as_str())).collect();
    assert_eq!(warned, [(Some(Layer::Repo), "terminal")]);

    // 途中の階層の壊れた表（その上の階層の表に消される）も、下の階層の表を消さずに警告にする
    let snap = ConfigSnapshot::build(vec![
        global(),
        layer(Layer::Repo, "terminal = 5"),
        layer(Layer::Task, "[terminal]\nfont_size = 'big'"),
    ]);
    assert_eq!((snap.config.terminal.font_size, snap.config.terminal.scrollback), (14, 500));
    let warned: Vec<_> = snap.warnings.iter().map(|w| (w.layer, w.path.as_str())).collect();
    assert_eq!(warned, [(Some(Layer::Repo), "terminal"), (Some(Layer::Task), "terminal.font_size")]);
}

#[test]
fn schedules_keep_unfinished_rows_so_the_settings_screen_can_fix_them() {
    // 設定画面の「項目を足す」は必須の項目を空で書く。読み込みで捨てると画面に出ず、直せない
    let blank = "[[schedules.list]]\nid = ''\nname = ''\nproject = ''\nagent = ''\nprompt = ''\ninterval_minutes = 1\n";
    let snap = ConfigSnapshot::build(vec![layer(Layer::Global, blank)]);
    assert_eq!(snap.config.schedules.list.len(), 1);
    assert!(snap.warnings.is_empty(), "{:?}", snap.warnings);
}

#[test]
fn schedules_warn_about_an_impossible_time_and_both_time_and_interval_but_keep_the_row() {
    // 画面の scheduleProblem（ui/src/domain/schedule-due.ts）と同じ判定。行は捨てない（設定画面で直せるように）
    let row = |extra: &str| {
        format!(
            "[[schedules.list]]\nid = 's'\nname = 'n'\nproject = 'web-app'\nagent = 'claude'\nprompt = 'p'\n{extra}\n"
        )
    };
    let toml = [
        "time = '09:60'",
        "time = '24:00'",
        "time = '9:30'",
        "time = '23:59'",
        "time = '08:00'\ninterval_minutes = 30",
        "time = ''\ninterval_minutes = 30",
    ]
    .map(row)
    .concat();
    let snap = ConfigSnapshot::build(vec![layer(Layer::Repo, &toml)]);
    assert_eq!(snap.config.schedules.list.len(), 6);
    let warned: Vec<_> = snap.warnings.iter().map(|w| (w.layer, w.path.as_str())).collect();
    assert_eq!(
        warned,
        [
            (Some(Layer::Repo), "schedules.list[0].time"),
            (Some(Layer::Repo), "schedules.list[1].time"),
            (Some(Layer::Repo), "schedules.list[2].time"),
            (Some(Layer::Repo), "schedules.list[4].time"),
        ],
        "{:?}",
        snap.warnings
    );
    assert!(snap.warnings[3].message.contains("どちらか一方"), "{:?}", snap.warnings[3]);
}

#[test]
fn an_unknown_key_in_a_named_table_drops_only_that_key() {
    // 下の階層が足したものを、上の階層で無効にする。同じ表の知らないキー 1 つで enabled = false まで捨てると、有効に戻る
    let snap = ConfigSnapshot::build(vec![
        layer(
            Layer::Global,
            "[mcp.servers.web]\ncommand = 'npx'\n[agents.profiles.mine]\ncommand = 'mine'\n\
             [layout.presets.wide]\n[appearance.theme_overrides.dark]\ncolors = { bg = '#000' }",
        ),
        layer(
            Layer::Repo,
            "[mcp.servers.web]\nenabled = false\ntypo = 1\nenv = { A = 'a', B = 2 }\n\
             [agents.profiles.mine]\nenabled = false\ntypo = 1\n\
             [layout.presets.wide]\ntypo = 1\n[appearance.theme_overrides.dark]\ntypo = 1",
        ),
    ]);
    let web = &snap.config.mcp.servers["web"];
    assert_eq!((web.command.as_str(), web.enabled), ("npx", false));
    assert_eq!(web.env.get("A").map(String::as_str), Some("a"), "env の型違いの値だけを捨てる");
    assert!(!snap.config.agents.profiles["mine"].enabled);
    assert!(snap.config.layout.presets.contains_key("wide"));
    assert_eq!(snap.config.appearance.theme_overrides["dark"].colors["bg"], "#000");
    let mut paths: Vec<_> = snap.warnings.iter().map(|w| w.path.as_str()).collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            "agents.profiles.mine.typo",
            "appearance.theme_overrides.dark.typo",
            "layout.presets.wide.typo",
            "mcp.servers.web.env.B",
            "mcp.servers.web.typo"
        ]
    );
    assert!(snap.warnings.iter().all(|w| w.layer == Some(Layer::Repo)), "{:?}", snap.warnings);
}

#[test]
fn a_bad_enabled_or_agents_disables_the_server_or_profile() {
    // 止める・絞るつもりで書いた値が型違いで捨てられても、「有効・全エージェント」で起動しない
    let snap = ConfigSnapshot::build(vec![
        layer(Layer::Global, "[mcp.servers.lower]\ncommand = 'npx'\n[agents.profiles.lower]\ncommand = 'lower'"),
        layer(
            Layer::Repo,
            "[mcp.servers.only-here]\ncommand = 'npx'\nenabled = 'no'\n\
             [mcp.servers.limited]\ncommand = 'npx'\nagents = 'codex'\nenabled = true\n\
             [mcp.servers.emptied]\ncommand = 'npx'\nagents = [1]\n\
             [mcp.servers.lower]\nenabled = 'no'\n\
             [mcp.servers.typo]\ncommand = 'npx'\ntypo = 1\n\
             [agents.profiles.mine]\ncommand = 'mine'\nenabled = 'false'\n\
             [agents.profiles.lower]\nenabled = 'false'\n\
             [agents.profiles.other]\ncommand = 'other'\nagents = 'codex'",
        ),
    ]);
    assert!(
        snap.config.agents.profiles["other"].enabled,
        "プロファイルに agents の項目は無いので、そのキーだけを捨てる"
    );
    let servers = &snap.config.mcp.servers;
    for name in ["only-here", "limited", "emptied", "lower"] {
        assert!(!servers[name].enabled, "{name}");
    }
    assert!(servers["typo"].enabled, "ほかの知らないキーは、そのキーだけを捨てる");
    assert_eq!(servers["lower"].command, "npx", "下の階層の定義は残る");
    assert!(!snap.config.agents.profiles["mine"].enabled);
    assert!(!snap.config.agents.profiles["lower"].enabled);
    let disabled: Vec<_> =
        snap.warnings.iter().filter(|w| w.message.contains("無効にしました")).map(|w| w.path.as_str()).collect();
    assert_eq!(disabled.len(), 6, "{:?}", snap.warnings);
}

#[test]
fn a_bad_element_of_a_replaced_list_is_warned_with_its_layer() {
    let snap = ConfigSnapshot::build(vec![layer(Layer::Repo, "[appearance]\ntask_card_meta = ['approval', 'nope']")]);
    assert_eq!(snap.warnings.len(), 1);
    assert_eq!(snap.warnings[0].layer, Some(Layer::Repo), "{:?}", snap.warnings);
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
    assert!(snap.rules[0].rule.locked && snap.rules[0].rule.action == RuleAction::Deny);
    assert!(!snap.rules[1].rule.locked, "リポジトリの locked は外される");
    assert_eq!(snap.warnings.len(), 2);
    // 判定（locked deny が先に効く）は asterism-core の tests/approval.rs
}

#[test]
fn rules_with_bad_globs_are_dropped_with_a_warning() {
    let snap = ConfigSnapshot::build(vec![layer(
        Layer::Repo,
        "[[approval.rules]]\ncommand = 'npm [test'\naction = 'allow'\n\
         [[approval.rules]]\npaths = ['src/{a']\naction = 'deny'\n\
         [[approval.rules]]\ncommand = 'npm *'\npaths = ['src/**']\naction = 'allow'",
    )]);
    assert_eq!(snap.rules.iter().map(|r| r.index).collect::<Vec<_>>(), [2]);
    let messages: Vec<_> = snap.warnings.iter().map(|w| (w.path.as_str(), w.message.as_str())).collect();
    assert_eq!(
        messages,
        [
            ("approval.rules[0]", "不正な glob があるため無視しました: npm [test"),
            ("approval.rules[1]", "不正な glob があるため無視しました: src/{a"),
        ]
    );
    // 画面に渡す形（階層・番号・ルール）は変えない
    assert_eq!(
        serde_json::to_value(&snap.rules[0]).unwrap(),
        serde_json::json!({ "layer": "repo", "index": 2, "rule": { "agent": "*", "command": "npm *", "paths": ["src/**"], "action": "allow" } })
    );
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
         [appearance]\ntask_card_meta = ['approval', 'no_such_meta']",
    )]);
    use asterism_config::model::{appearance::CardMeta, layout::RightView};
    assert_eq!(snap.config.layout.right_panel.views, [RightView::Scm, RightView::Explorer]);
    let commands: Vec<_> = snap.config.layout.menus.task_context.iter().map(|e| e.command.as_str()).collect();
    assert_eq!(commands, ["task.openInNewWindow", "-"], "壊れた行だけ捨てる");
    assert_eq!(snap.config.appearance.task_card_meta, [CardMeta::Approval], "知らない項目だけ捨てる");
    let defaults = asterism_config::model::menu::Menus::default();
    assert_eq!(snap.config.layout.menus.tab_new, defaults.tab_new, "書かなかったメニューは既定のまま");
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

#[test]
fn agent_overrides_apply_after_all_layers_for_that_agent_only() {
    let layers = || {
        vec![
            layer(
                Layer::Global,
                "[approval]\nmode = 'full_access'\n\
                 [agents.profiles.codex.overrides.approval]\nmode = 'supervised'\n\
                 [agents.profiles.codex.overrides.terminal]\nfont_size = 15",
            ),
            layer(
                Layer::Repo,
                "[terminal]\nfont_size = 13\n\
                 [agents.profiles.codex.overrides.agents]\ndefault = 'x'\n\
                 [[agents.profiles.codex.overrides.approval.rules]]\naction = 'allow'",
            ),
        ]
    };
    let plain = ConfigSnapshot::build(layers());
    assert_eq!(plain.config.approval.mode, ApprovalMode::FullAccess);
    assert_eq!(plain.config.terminal.font_size, 13);

    let claude = ConfigSnapshot::build_for(layers(), Some("claude"));
    assert_eq!(claude.config.approval.mode, ApprovalMode::FullAccess, "ほかのエージェントの上書きは効かない");

    let codex = ConfigSnapshot::build_for(layers(), Some("codex"));
    assert_eq!(codex.config.approval.mode, ApprovalMode::Supervised);
    assert_eq!(codex.config.terminal.font_size, 15, "グローバルの上書きも、上書きの無いリポジトリの値より強い");
    assert_eq!(codex.provenance["terminal.font_size"], Layer::Global);
    assert_eq!(codex.config.agents.default, "claude", "上書きの中の agents は使わない");
    let paths: Vec<_> = codex.warnings.iter().map(|w| w.path.as_str()).collect();
    assert_eq!(paths, ["agents.profiles.codex.overrides.agents", "agents.profiles.codex.overrides.approval.rules"]);
}

#[test]
fn an_array_for_a_key_that_is_not_a_list_is_dropped_with_a_warning_not_a_panic() {
    let s = ConfigSnapshot::build(vec![layer(
        Layer::Global,
        "foo = [1]\n[terminal]\nfont_size = []\nscrollback = 500\n[worktree.setup]\ncomands = [\"npm install\"]\n",
    )]);
    assert_eq!(s.config.terminal.scrollback, 500, "ほかの値は残る");
    assert!(s.warnings.len() >= 3, "{:?}", s.warnings);
}

#[test]
fn a_default_profile_that_does_not_exist_falls_back_to_the_lower_layer_with_a_warning() {
    // 無い名前のままだと、その名前のタブが既定のシェルで開く
    let snap = ConfigSnapshot::build(vec![
        layer(Layer::Global, "[terminal]\ndefault_profile = 'bash'"),
        layer(Layer::Repo, "[terminal]\ndefault_profile = '../..'"),
    ]);
    assert_eq!(snap.config.terminal.default_profile, "bash");
    let warned: Vec<_> = snap.warnings.iter().map(|w| (w.layer, w.path.as_str())).collect();
    assert_eq!(warned, [(Some(Layer::Repo), "terminal.default_profile")]);
    assert!(snap.warnings[0].message.contains("../.."), "{}", snap.warnings[0].message);

    // プロファイルは下の階層、既定のプロファイルは上の階層に書いてもよい
    let snap = ConfigSnapshot::build(vec![
        layer(Layer::Global, "[terminal.profiles.fish]\ncommand = 'fish'"),
        layer(Layer::Task, "[terminal]\ndefault_profile = 'fish'"),
    ]);
    assert_eq!(snap.config.terminal.default_profile, "fish");
    assert!(snap.warnings.is_empty(), "{:?}", snap.warnings);
}

#[test]
fn a_missing_default_profile_is_checked_even_when_an_empty_profile_table_cannot_be_removed() {
    // 空の表（必須の command が無い）は来歴が無く外せないまま残るが、既定のプロファイルの確かめは飛ばさない
    let snap = ConfigSnapshot::build(vec![
        layer(
            Layer::Global,
            "[terminal]
default_profile = 'bash'",
        ),
        layer(
            Layer::Repo,
            "[terminal]
default_profile = 'fish'
[terminal.profiles.fish]
",
        ),
    ]);
    assert_eq!(snap.config.terminal.default_profile, "bash");
    assert!(snap.warnings.iter().any(|w| w.path == "terminal.default_profile"), "{:?}", snap.warnings);
}

#[test]
fn a_broken_profile_override_in_a_higher_layer_keeps_the_lower_default_profile() {
    // 上の階層の壊れた上書きは捨てて合成し直すと定義が戻るので、既定のプロファイルまで捨てない
    let snap = ConfigSnapshot::build(vec![
        layer(
            Layer::Global,
            "[terminal]
default_profile = 'fish'
[terminal.profiles.fish]
command = 'fish'",
        ),
        layer(
            Layer::Repo,
            "[terminal.profiles.fish]
command = 123",
        ),
    ]);
    assert_eq!(snap.config.terminal.default_profile, "fish");
    assert!(snap.warnings.iter().all(|w| w.path != "terminal.default_profile"), "{:?}", snap.warnings);
}
