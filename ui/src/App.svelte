<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { CommandRegistry } from './app/commands';
  import { FileOpeners } from './app/file-openers';
  import { createPorts } from './app/composition';
  import { provideApp } from './app/context';
  import { registerAppCommands } from './app/app-commands';
  import { registerCoreCommands } from './app/core-commands';
  import { installKeybindings } from './app/keyboard';
  import { configPendingTask } from './app/config-pending';
  import { whenContext } from './app/when-context';
  import { ConfigStore } from './app/stores/config.svelte';
  import { PrStore } from './app/stores/prs.svelte';
  import { SessionStore } from './app/stores/sessions.svelte';
  import { TerminalAgentStore } from './app/stores/terminal-agents.svelte';
  import { InstalledCliStore } from './app/stores/installed-cli.svelte';
  import { InboxStore } from './app/stores/inbox.svelte';
  import { inboxFromAgent } from './domain/inbox';
  import { launchAgent } from './app/agent-launch';
  import { startScheduler } from './app/scheduler';
  import { installCrashCapture } from './app/crash-capture';
  import { noticeNewCrashes } from './app/crash-notice';
  import { focusAgentTab } from './app/focus-agent';
  import { checkForUpdate } from './app/update-check';
  import { loadCodexHookTrust } from './app/codex-hook-trust';
  import { ReviewNotesStore } from './app/stores/review-notes.svelte';
  import { programOf } from './domain/launcher-form';
  import { TaskStore } from './app/stores/tasks.svelte';
  import { UiStore } from './app/stores/ui.svelte';
  import { WindowStore } from './app/stores/windows.svelte';
  import { applyAppearance, applyBackdrop, applyCustomCss } from './app/theme';
  import { backdropImage } from './domain/translucency';
  import { agentLaunchSpec } from './domain/agent-launch';
  import { configContextOf } from './domain/task';
  import Shell from './features/shell/Shell.svelte';

  // 組み立て: ports（adapter の選択）→ store → 画面
  const ports = createPorts();
  // 画面の捕まえていないエラーを crashes/ に書く（外へは送らない）。初期化中のエラーも拾うよう、最初に付ける
  const stopCrashCapture = installCrashCapture(ports.desktop);
  const config = new ConfigStore(ports.config);
  const tasks = new TaskStore(ports.tasks, ports.projects, ports.repoGit, ports.core, () => config.snapshot?.config.agents.default ?? 'claude');
  const sessions = new SessionStore(
    ports,
    () => config.snapshot?.config.timeline.max_events_in_memory ?? 500,
    // 起こすタスクの文脈（リポジトリ・タスク・エージェントの階層と上書き）で設定を読む（開いているタスクの設定ではなく）
    (t) => ports.config.snapshot(configContextOf(t)).then((s) => agentLaunchSpec(s.config, t.agent)),
  );
  const commands = new CommandRegistry();
  const files = new FileOpeners();
  const ui = new UiStore();
  const windows = new WindowStore(ports.windows, tasks);
  // PR はタスクの付帯情報にも保存する（起動し直してもカードに出す。K63）
  const prs = new PrStore((task, pr) => void ports.core.run('task.setMeta', { task, key: 'pr', value: pr }).catch((e) => console.error('PR を保存できません', e)));
  const agents = new TerminalAgentStore(ports.terminal);
  const installed = new InstalledCliStore(ports.core);
  const reviewNotes = new ReviewNotesStore(ports.core, (id) => tasks.byId(id));
  const inbox = new InboxStore(localStorage);
  const app = { ports, config, tasks, sessions, commands, files, ui, windows, prs, agents, installed, reviewNotes, inbox };
  provideApp(app);

  // タスク専用の別ウィンドウなら、サイドバーを出さずにそのタスクだけを開く
  const windowTask = ports.windows.currentTask();
  ui.taskWindow = windowTask !== null;
  if (windowTask) ui.sidebarOpen = false;
  // 受信箱: ターミナルのエージェントの承認待ち・作業の完了を入れる（書くのはメインのウィンドウだけ）。
  // 開いて見ているタスクのもの（窓が前にあるとき）は入れない。タスクを開いたら、そのタスクの分は既読にする
  if (!windowTask)
    agents.onChange = (a, before) => {
      const item = inboxFromAgent(before, a.state);
      if (item && !(a.task === tasks.activeId && document.hasFocus())) inbox.add(item.kind, a.task, item.detail);
    };
  $effect(() => {
    const id = tasks.activeId;
    if (id) untrack(() => inbox.markTaskRead(id));
  });

  let ready = $state(false);

  let keys: ReturnType<typeof installKeybindings> | undefined;
  // 開いているタスクの設定を読み終えたら、読んでいる間に押したキーを、そのタスクのキー割り当てで引き直して流す
  $effect(() => {
    if (configPendingTask(app)) return;
    const id = tasks.activeId;
    untrack(() => keys?.flush(id));
  });

  onMount(() => {
    let unregisterCore = () => {};
    void (async () => {
      const [, , off] = await Promise.all([
        config.init(),
        tasks.init(),
        registerCoreCommands(commands, ports.core, () => tasks.activeId),
        ports.layoutState.init(),
      ]);
      unregisterCore = off;
      if (windowTask) tasks.activeId = tasks.byId(windowTask)?.id ?? null;
      ready = true;
    })();
    const unwatch = windows.watch();
    const unwatchAgents = agents.init();
    // CLI の agent.launch（メインのウィンドウだけが受ける。別ウィンドウも受けると 2 回起動する）
    const unwatchLaunch = windowTask ? () => {} : ports.terminal.onLaunchRequest((r) => void launchAgent(app, r).catch((e) => console.error('エージェントを起動できません', e)));
    // 定期実行（メインのウィンドウで 1 つだけ。アプリを開いている間だけ）
    const stopScheduler = windowTask ? () => {} : startScheduler(app, localStorage);
    // メニューバーのアイコンで選んだ承認待ちのエージェントへ移る（Rust はメインのウィンドウにだけ送る）
    const unwatchTray = windowTask ? () => {} : ports.windows.onFocusRequest((r) => void focusAgentTab(app, r.task, r.panel));
    // 新しい版を確かめる（メインのウィンドウだけ。公開鍵を設定していない版では確かめない）
    if (!windowTask) void checkForUpdate(app, false);
    // Codex に渡すフックの信頼の印を、Codex 自身に出させる（ウィンドウごとに持つ。2 つ目からは Rust が覚えたものを返す）
    void loadCodexHookTrust(ports.codexHookTrust);
    // 前に知らせた後に増えたクラッシュを受信箱で知らせる（メインのウィンドウだけ）
    if (!windowTask) void noticeNewCrashes(ports.desktop, inbox, localStorage).catch((e) => console.error('クラッシュの一覧を読めません', e));
    commands.setContext(() => whenContext(app));
    const unregister = registerAppCommands(app);
    keys = installKeybindings(
      () => config.snapshot?.config.keybindings.bindings ?? [],
      commands,
      () => configPendingTask(app),
      () => tasks.activeId,
    );
    return () => {
      keys?.uninstall();
      unregister();
      unregisterCore();
      tasks.dispose();
      unwatch();
      unwatchAgents();
      unwatchLaunch();
      stopScheduler();
      stopCrashCapture();
      unwatchTray();
    };
  });

  // 開いているタスクが変わったら、その文脈（リポジトリ・タスク階層）で設定を読み直す。
  // タスクのオブジェクトは core のイベントのたびに作り直されるので、文脈を文字列にして、変わったときだけ読み直す
  const configContextKey = $derived(JSON.stringify(configContextOf(tasks.active)));
  $effect(() => {
    const ctx = JSON.parse(configContextKey);
    untrack(() => void config.useContext(ctx)); // useContext は ctx を書き換えるので追跡しない
  });

  // 外観と配色テーマ。設定が変わるたびにテーマの一覧も読み直す（themes/ のファイルの変更も設定の変更として届く）
  $effect(() => {
    const appearance = config.snapshot?.config.appearance;
    if (!appearance) return;
    applyAppearance(appearance, untrack(() => ui.themes));
    let stale = false;
    void ports.themes.list().then((themes) => {
      if (stale) return;
      ui.themes = themes;
      applyAppearance(appearance, themes);
    });
    const css = appearance.custom_css;
    void (css ? ports.themes.customCss(css) : Promise.resolve(null)).then((text) => !stale && applyCustomCss(text));
    return () => (stale = true);
  });

  // ウィンドウの後ろのすりガラス。オン・オフが変わったときだけ付け直す（付けるたびに OS の部品を入れ直すため）
  const translucent = $derived(config.snapshot ? config.snapshot.config.appearance.translucency.enabled : null);
  $effect(() => {
    if (translucent !== null) void ports.translucency.setWindowEffect(translucent).catch((e) => console.error('ウィンドウを半透明にできません', e));
  });
  // 半透明の後ろに敷く画像。名前が変わったときだけ読み直し、前の URL は放す
  const backdrop = $derived(config.snapshot ? backdropImage(config.snapshot.config.appearance.translucency) : null);
  $effect(() => {
    const name = backdrop;
    if (!name) return applyBackdrop(null);
    let url: string | null = null;
    let stale = false;
    void ports.translucency.imageUrl(name).then((u) => {
      if (stale) return u && URL.revokeObjectURL(u);
      url = u;
      applyBackdrop(u);
    });
    return () => {
      stale = true;
      if (url) URL.revokeObjectURL(url);
    };
  });

  // 起動項目のコマンドが、この PC のターミナルから起動できるかを調べる（カスタマイズの画面で「この PC にありません」と出す）
  $effect(() => {
    const defs = config.snapshot?.config.layout.menus.launchers;
    if (defs) installed.check(defs.filter((d) => d.kind === 'command').map((d) => programOf(d.command ?? '')));
  });

  // サイドバーの既定の幅（設定 layout.sidebar）。ドラッグで変えた幅はそのまま
  $effect(() => {
    const sidebar = config.snapshot?.config.layout.sidebar;
    if (sidebar) ui.defaultSidebarWidth = sidebar.width;
  });

  // 一覧にあるタスクのチャットを始める（起動時のものも、CLI や別ウィンドウで後から足されたものも）。
  // 「ターミナルで起動」で作ったタスクはチャットを始めない。1 つが壊れていても、ほかは始める
  $effect(() => {
    if (!ready) return;
    // 作成の途中（権限をまだ書いていない）のタスクは始めない
    const targets = tasks.list.filter((t) => (!windowTask || t.id === windowTask) && t.launch?.mode !== 'terminal' && !t.launch?.preparing);
    untrack(() => {
      for (const t of targets) {
        try {
          sessions.start(t);
        } catch (e) {
          console.error(`タスク ${t.id} のチャットを始められない`, e);
        }
      }
    });
  });
</script>

{#if ready && windowTask && !tasks.active}
  <!-- shortcut: タスクはウィンドウごとにメモリで持つので、起動した後に作ったタスクは別ウィンドウで見つからない。SQLite に保存するようになったら直る -->
  <div class="a-glass grid h-full place-items-center bg-bg text-muted" data-tauri-drag-region>このタスクはこのウィンドウでは開けません</div>
{:else if ready}
  <Shell />
{:else}
  <div class="grid h-full place-items-center text-muted">読み込み中…</div>
{/if}
