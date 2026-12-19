//! 組み立て（composition root）。ロジックは crates/ 側に置く。

mod agent_hook;
mod agent_launch;
mod agent_skill;
mod approval_decider;
mod approval_paths;
mod claude_settings;
mod codex_hook;
mod commands;
mod core_events;
mod home_lock;
mod hooks_observer;
mod notify_observer;
mod secret_exec;
mod socket;
mod socket_handler;
mod state;
mod terminal_agents;
mod terminal_status;
mod tray;
mod updater;
mod watcher;

use asterism_adapter_config_fs::paths::ConfigPaths;
use tauri::Manager;

pub fn run() {
    let paths = ConfigPaths::from_env().expect("HOME か ASTERISM_HOME が必要");
    // panic を crashes/ に書く（外へは送らない。次に起動したとき画面が受信箱で知らせる）
    asterism_adapter_macos::crash::install_panic_hook(
        asterism_adapter_macos::crash::dir(&paths.home),
        env!("CARGO_PKG_VERSION"),
    );
    // 同じホームのアプリは 1 つだけ（DB を 2 つのアプリで持たない）。終わるまでロックを持つ
    let _home = match home_lock::acquire(&paths.home) {
        Ok(lock) => lock,
        Err(m) => {
            eprintln!("asterism: {m}。こちらは起動しません");
            std::process::exit(1);
        }
    };
    let context = tauri::generate_context!();
    let builder =
        tauri::Builder::default().plugin(tauri_plugin_dialog::init()).plugin(tauri_plugin_notification::init());
    // 自動更新は公開鍵と取りに行く先を tauri.conf.json に書いたときだけ入れる（無いあいだは確かめない。docs/release.md）
    let builder = if updater::enabled(context.config()) {
        builder.plugin(tauri_plugin_updater::Builder::new().build())
    } else {
        builder
    };
    builder
        .setup(move |app| {
            // グローバル設定のファイルを、なければ作る
            asterism_adapter_config_fs::seed::seed_if_missing(&paths.global(), false)?;
            let state = state::AppState::new(paths.clone());
            // 前の版が入れていたデモのプロジェクトを一覧から外す
            asterism_core::legacy_demo::remove_from_projects(&paths.home, &state.core);
            core_events::forward(app.handle().clone(), &state.core);
            // 閉じたときのターミナルの出力を残し、次に開いたときに戻す（DESIGN §9-8）
            state.core.keep_terminal_output(paths.home.join("terminals"));
            terminal_status::start(state.core.terminals(), paths.clone());
            state.core.conversations().set_decider(approval_decider::decider(paths.clone()));
            // 会話で起きたこと: フックを動かし、通知を出す
            let conversations = state.core.conversations();
            let hooks = hooks_observer::observer(paths.clone());
            let notify = notify_observer::observer(
                app.handle().clone(),
                paths.clone(),
                conversations.clone(),
                state.core.terminals(),
            );
            let happened: asterism_session::conversations::Observer =
                std::sync::Arc::new(move |what, session, ctx, detail| {
                    hooks(what, session, ctx, detail);
                    notify(what, session, ctx, detail);
                });
            conversations.set_observer(happened.clone());
            // ターミナルで動くエージェントの TUI も、同じフックと通知に流す（P9）
            terminal_agents::start(app.handle().clone(), &state.core.terminals(), happened);
            // メニューバーのアイコン（承認待ちの数と一覧。設定 appearance.tray で隠せる）
            tray::start(app.handle(), paths.clone(), conversations.clone(), state.core.terminals());
            // エージェントの TUI のフック（Claude Code の --settings・Codex の -c hooks.… と、それが呼ぶ agent.hook）
            agent_hook::register(&state.core, paths.clone());
            // CLI の agent.launch（エージェントがほかのエージェントに仕事を割り振る）。起動は画面に頼む
            agent_launch::register(&state.core, app.handle().clone());
            if let Err(e) = claude_settings::write(&paths.home) {
                eprintln!("asterism: Claude Code のフックの設定を書けません: {e}");
            }
            // Codex の TUI のフック（起動の引数 -c hooks.… が呼ぶ入口。セッション ID を受ける）
            if let Err(e) = codex_hook::write(&paths.home) {
                eprintln!("asterism: Codex のフックの入口を書けません: {e}");
            }
            // MCP サーバー・エージェントの環境変数の keychain: を、起動するときに読む入口
            if let Err(e) = secret_exec::write(&paths.home) {
                eprintln!("asterism: キーチェーンを読む入口を書けません: {e}");
            }
            // エージェントが Asterism を操作するためのスキル（~/.claude/skills などに。確認用のホームでは書かない）
            if let Some(home) = std::env::var_os("HOME") {
                agent_skill::install(std::path::Path::new(&home), std::env::var_os("ASTERISM_HOME").is_some());
            }
            state.keep_socket(socket::start(&paths.home, state.core.clone()));
            // 監視できなくても起動は続ける（外での設定の変更に追いつかないだけ）
            match watcher::start(app.handle().clone(), &state) {
                Ok(w) => state.keep_watcher(w),
                Err(e) => eprintln!("asterism: 設定の変更を見られません: {e}"),
            }
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::config_snapshot::config_snapshot,
            commands::config_profiles::config_profiles,
            commands::config_profile_use::config_profile_use,
            commands::config_profile_bind::config_profile_bind,
            commands::config_profile_export::config_profile_export,
            commands::config_schema::config_schema,
            commands::path_resolve::path_resolve,
            commands::open_url::open_url,
            commands::open_path::open_path,
            commands::paste_image_save::paste_image_save,
            commands::custom_css_read::custom_css_read,
            commands::background_import::background_import,
            commands::background_read::background_read,
            commands::themes_list::themes_list,
            commands::config_set::config_set,
            commands::config_open::config_open,
            commands::core_commands::core_commands,
            commands::core_run::core_run,
            commands::core_run::core_run_slow,
            commands::crash::crash_report,
            commands::crash::crash_list,
            commands::crash::crash_open,
            commands::update::update_check,
            commands::update::update_install,
            commands::approval_decide::approval_decide,
            commands::project_trash::project_trash,
            commands::repo_icon::repo_icon,
            commands::repo_is_git::repo_is_git,
            commands::repo_git_init::repo_git_init,
            commands::git_available::git_available,
            commands::codex_hook_trust::codex_hook_trust,
            commands::repo_branch::repo_branch,
            commands::task_window::task_window_open,
            commands::task_window::task_window_focus,
            commands::terminal_attach::terminal_attach,
            commands::terminal_attach::terminal_detach,
            commands::agent_attach::agent_attach,
            commands::agent_attach::agent_detach,
            commands::preview::preview_show,
            commands::preview::preview_hide,
            commands::preview::preview_close,
        ])
        .build(context)
        .expect("Asterism を起動できない")
        .run(|app, event| {
            // 終わるときは、動いているシェルとエージェントを全部止める（子のプロセスを残さない）
            if let tauri::RunEvent::Exit = event {
                app.state::<state::AppState>().core.terminals().close_all();
                app.state::<state::AppState>().core.conversations().stop_all();
            }
        });
}
