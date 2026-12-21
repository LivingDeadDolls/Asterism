<script lang="ts">
  import 'virtual:dockview.css';
  import { createDockview, type DockviewApi } from 'dockview-core';
  import { getAllContexts, onMount, untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import type { PanelKind } from '../../domain/config/types.gen';
  import { addExistingTerminal, hasPanels, openAnotherPanel, retarget, showInitial } from './layout-ops';
  import { LAUNCHED_PANEL_PREFIX } from '../../domain/terminal-saved';
  import type { PanelParams } from '../../domain/panel';
  import { configContextOf } from '../../domain/task';
  import { inBulk, isBulk } from './bulk';
  import { terminalAppears } from './launched-terminal';
  import { layoutStep } from './layout-switch';
  import { DOCK_MESSAGES } from './dock-messages';
  import { registerLauncherCommands } from './launcher-commands';
  import { registerUserCommands } from './user-commands';
  import { registerWorkspaceCommands } from './workspace-commands';
  import { LayoutGate } from './layout-gate';
  import { PANELS } from './panel-registry';
  import { keepActiveTabVisible } from './scroll-active-tab';
  import { SvelteHeaderActions } from './SvelteHeaderActions';
  import TabActions from './TabActions.svelte';
  import CornerToggles from './CornerToggles.svelte';
  import TrafficLightSpacer from './TrafficLightSpacer.svelte';
  import { SveltePanelRenderer } from './SveltePanelRenderer';
  import { SvelteTabRenderer } from './SvelteTabRenderer';
  import { SvelteWatermark } from './SvelteWatermark';

  const app = useApp();
  const { tasks, config, ports, ui } = app;
  const contexts = getAllContexts();

  let host: HTMLDivElement;
  let api = $state<DockviewApi | null>(null);
  /** 配置を出しているタスク。タブを足す effect は、これが開いているタスクになるまで待つ（前のタスクの配置に足さない） */
  let shownTask = $state<string | null>(null);
  // タブを足すコマンドは、shownTask がそのタスクになるまで後回しにする（前のタスクの設定で開かない）
  const gate = new LayoutGate();

  const layoutConfig = () => config.snapshot?.config.layout;

  /** 今の配置を保存する。タブが 1 つもない配置は保存しない（次に開いたとき初期配置に戻すため） */
  function save(dock: DockviewApi, taskId: string) {
    if (dock.panels.length) ports.layoutState.save(taskId, dock.toJSON());
    else ports.layoutState.forget(taskId);
  }

  /** タスクを切り替える: 今の配置を保存し、次のタスクの配置（なければ初期配置）を出す。 */
  function show(taskId: string) {
    if (!api) return;
    inBulk(() => showLayout(taskId));
    gate.show(taskId);
  }

  function showLayout(taskId: string) {
    if (!api) return;
    const remember = layoutConfig()?.remember_per_task ?? true;
    if (shownTask && remember) save(api, shownTask);
    shownTask = taskId;
    const saved = remember ? ports.layoutState.load(taskId) : null;
    try {
      if (saved && hasPanels(saved)) return api.fromJSON(retarget(saved, taskId) as ReturnType<DockviewApi['toJSON']>);
    } catch {
      ports.layoutState.forget(taskId); // 壊れた保存は捨てて初期配置にする
    }
    showInitial(api, layoutConfig()?.default, taskId, tasks.byId(taskId)?.launch?.mode === 'chat');
  }

  function hide() {
    if (!api || !shownTask) return;
    if (layoutConfig()?.remember_per_task ?? true) save(api, shownTask);
    shownTask = null;
    gate.show(null);
    inBulk(() => api!.clear());
  }

  onMount(() => {
    const dock = createDockview(host, {
      className: 'dockview-theme-asterism',
      messages: DOCK_MESSAGES,
      // あふれたタブの一覧は dockview の「⌄ 4」をやめ、TabActions のタブ数ボタンで出す
      disableTabsOverflowList: true,
      defaultTabComponent: 'asterism-tab',
      createTabComponent: () => new SvelteTabRenderer(contexts),
      createLeftHeaderActionComponent: (group) => new SvelteHeaderActions(group, contexts, TabActions, 'flex h-full items-center pl-1'),
      createRightHeaderActionComponent: (group) => new SvelteHeaderActions(group, contexts, CornerToggles, 'flex h-full items-center pr-1'),
      createPrefixHeaderActionComponent: (group) => new SvelteHeaderActions(group, contexts, TrafficLightSpacer, 'h-full'),
      createWatermarkComponent: () => new SvelteWatermark(contexts),
      createComponent: ({ name }) => {
        const component = PANELS[name as PanelKind];
        // 保存済みの配置に、もう無い種類のタブ（以前の settings など）があれば、show() がその保存を捨てる
        if (!component) throw new Error(`不明なタブ: ${name}`);
        return new SveltePanelRenderer(component, contexts);
      },
    });
    api = dock;
    // タブ列の空いている部分（タブの右）を掴んで窓を動かせるようにする（上の帯をなくしたので、ここが窓の上端になる）
    const activeTabVisible = keepActiveTabVisible(dock);
    const dragRegion = dock.onDidAddGroup((g) => g.element.querySelector('.dv-void-container')?.setAttribute('data-tauri-drag-region', ''));
    const saveSoon = dock.onDidLayoutChange(() => {
      if (shownTask && layoutConfig()?.remember_per_task) save(dock, shownTask);
    });

    // タブを閉じたターミナルだけ、シェルを止める（タスクの切り替え・配置の作り直しでは外すだけ）
    const closed = dock.onDidRemovePanel((panel) => {
      const params = panel.params as PanelParams | undefined;
      if (isBulk() || params?.kind !== 'terminal') return;
      const task = tasks.byId(params.taskId);
      if (task) void ports.terminal.close(task, panel.id);
    });
    const offs = registerWorkspaceCommands(app, dock, gate);
    return () => {
      closed.dispose();
      saveSoon.dispose();
      dragRegion.dispose();
      activeTabVisible.dispose();
      offs();
      dock.dispose();
    };
  });

  // ユーザーコマンド（設定 terminal.commands）。中身が変わったときだけ外して登録し直す
  const userCommandsKey = $derived(JSON.stringify(config.snapshot?.config.terminal.commands ?? {}));
  $effect(() => {
    const defs = JSON.parse(userCommandsKey);
    const dock = api;
    if (dock) return untrack(() => registerUserCommands(app, dock, defs, gate));
  });

  // 起動項目（設定 layout.menus.launchers）。中身が変わったときだけ外して登録し直す
  const launchersKey = $derived(JSON.stringify(config.snapshot?.config.layout.menus.launchers ?? []));
  $effect(() => {
    const defs = JSON.parse(launchersKey);
    const dock = api;
    if (dock) return untrack(() => registerLauncherCommands(app, dock, defs, gate));
  });

  // CLI から起動したエージェント（agent.launch）のターミナルを、そのタスクを開いているときにタブにする（開いていなければ次に開いたとき）
  $effect(() => {
    const id = tasks.activeId;
    void ui.launchedPanels;
    const dock = api;
    if (!id || !dock || shownTask !== id) return;
    let stale = false;
    void ports.core.run('terminal.list', {}).then((list) => {
      if (stale || tasks.activeId !== id) return;
      for (const t of list as { task: string; panel: string; exited: boolean; foreground: string | null }[])
        if (t.task === id && t.panel.startsWith(LAUNCHED_PANEL_PREFIX) && !t.exited) addExistingTerminal(dock, t.panel, id, t.foreground ?? 'agent');
    });
    return () => (stale = true);
  });

  // 別ウィンドウ: CLI の agent.launch を起動するのはメインのウィンドウ（両方で起動すると 2 つになる）。こちらは頼みを見て、core にターミナルができたらタブにする
  $effect(() => {
    if (!ui.taskWindow) return;
    return ports.terminal.onLaunchRequest((r) => {
      if (r.task !== tasks.activeId) return;
      const list = () => ports.core.run('terminal.list', {}) as Promise<{ task: string; panel: string; exited: boolean }[]>;
      void terminalAppears(list, r.task, r.panel).then((ok) => ok && ui.launchedPanels++);
    });
  });

  // 設定の読み直しでは配置を作り直さない（ターミナルが消えるため）。タスクが変わったときだけ。
  // 新しいタスクの配置は、そのタスクの文脈で設定を読み終えてから出す（前のタスクの設定で初期配置のターミナルを起動しない）
  $effect(() => {
    const id = tasks.activeId;
    const step = api ? layoutStep(id, !!tasks.active, shownTask, config.isLoadedFor(configContextOf(tasks.active))) : null;
    if (step === 'show') untrack(() => show(id!));
    // 読み終えるまでと、タスクを選んでいない（別ウィンドウに出した直後など）ときは、前のタスクの表示を残さない
    if (step === 'hide') untrack(() => hide());
  });

  // 「ターミナルで起動」で作ったタスク: そのタスクを開いたら、エージェントの CLI を動かすターミナルを足す
  $effect(() => {
    const pending = ui.pendingTerminal;
    if (!api || !pending || tasks.activeId !== pending.taskId || shownTask !== pending.taskId) return;
    untrack(() => {
      ui.pendingTerminal = null;
      // 作ったばかりのタスクには初期配置の Terminal だけがある。エージェントのターミナルに置き換える（空のシェルを残さない）
      if (pending.replaceInitial && api!.panels.length === 1) api!.getPanel('terminal')?.api.close();
      openAnotherPanel(api!, 'terminal', pending.taskId, {
        extra: { command: pending.command, agent: pending.agent },
        titleTemplate: config.snapshot?.config.terminal.tab_title,
        beforeAdd: (id) => ui.freshTerminals.add(`${pending.taskId}\n${id}`),
      });
    });
  });
</script>

<!-- メニュー（⌄ など）はこの内側に収める（右パネルの上にはみ出さない） -->
<div bind:this={host} data-menu-boundary class="h-full w-full"></div>
