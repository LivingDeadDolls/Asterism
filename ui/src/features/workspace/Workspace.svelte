<script lang="ts">
  import 'virtual:dockview.css';
  import { createDockview, type DockviewApi } from 'dockview-core';
  import { getAllContexts, onMount, untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import type { PanelKind } from '../../domain/config/types.gen';
  import { applyPreset, hasPanels, openAnotherPanel, openPanel, retarget } from './layout-ops';
  import { PANELS } from './panel-registry';
  import { keepActiveTabVisible } from './scroll-active-tab';
  import { SvelteHeaderActions } from './SvelteHeaderActions';
  import TabActions from './TabActions.svelte';
  import TrafficLightSpacer from './TrafficLightSpacer.svelte';
  import { SveltePanelRenderer } from './SveltePanelRenderer';
  import { SvelteTabRenderer } from './SvelteTabRenderer';
  import { SvelteWatermark } from './SvelteWatermark';

  const { tasks, config, commands, ports, ui } = useApp();
  const contexts = getAllContexts();

  let host: HTMLDivElement;
  let api = $state<DockviewApi | null>(null);
  let shownTask: string | null = null;

  const layoutConfig = () => config.snapshot?.config.layout;

  /** 今の配置を保存する。タブが 1 つもない配置は保存しない（次に開いたとき初期配置に戻すため） */
  function save(dock: DockviewApi, taskId: string) {
    if (dock.panels.length) ports.layoutState.save(taskId, dock.toJSON());
    else ports.layoutState.forget(taskId);
  }

  /** タスクを切り替える: 今の配置を保存し、次のタスクの配置（なければ初期配置）を出す。 */
  function show(taskId: string) {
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
    const preset = layoutConfig()?.default;
    if (preset) applyPreset(api, preset, taskId);
  }

  function hide() {
    if (!api || !shownTask) return;
    if (layoutConfig()?.remember_per_task ?? true) save(api, shownTask);
    shownTask = null;
    api.clear();
  }

  onMount(() => {
    const dock = createDockview(host, {
      className: 'dockview-theme-asterism',
      // あふれたタブの一覧は dockview の「⌄ 4」をやめ、TabActions のタブ数ボタンで出す
      disableTabsOverflowList: true,
      defaultTabComponent: 'asterism-tab',
      createTabComponent: () => new SvelteTabRenderer(contexts),
      createRightHeaderActionComponent: (group) => new SvelteHeaderActions(group, contexts, TabActions, 'flex h-full items-center pr-1'),
      createPrefixHeaderActionComponent: (group) => new SvelteHeaderActions(group, contexts, TrafficLightSpacer, 'h-full'),
      createWatermarkComponent: () => new SvelteWatermark(contexts),
      createComponent: ({ name }) => {
        const component = PANELS[name as PanelKind];
        // 保存済みの配置に、もう無い種類のタブ（以前の settings など）があれば、show() がその保存を捨てる
        if (!component) throw new Error(`未知のタブ: ${name}`);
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

    const open = (kind: PanelKind) => () => tasks.activeId && openPanel(dock, kind, tasks.activeId);
    const offs = [
      commands.register('panel.openChat', open('chat')),
      commands.register('panel.openDiff', open('diff')),
      commands.register('panel.openTerminal', open('terminal')),
      commands.register('layout.reset', () => {
        const preset = layoutConfig()?.default;
        if (preset && tasks.activeId) applyPreset(dock, preset, tasks.activeId);
      }),
      commands.registerPrefix('layout.apply.', (name) => {
        const preset = layoutConfig()?.presets[name];
        if (preset && tasks.activeId) applyPreset(dock, preset, tasks.activeId);
      }),
    ];
    return () => {
      saveSoon.dispose();
      dragRegion.dispose();
      activeTabVisible.dispose();
      offs.forEach((off) => off());
      dock.dispose();
    };
  });

  // 設定の読み直しでは配置を作り直さない（ターミナルが消えるため）。タスクが変わったときだけ
  $effect(() => {
    const id = tasks.activeId;
    const ready = api && config.snapshot;
    if (id && ready && id !== shownTask) untrack(() => show(id));
    // タスクを選んでいない（別ウィンドウに出した直後など）ときは、前のタスクの表示を残さない
    if (!id && api && shownTask) untrack(() => hide());
  });

  // 「ターミナルで起動」で作ったタスク: そのタスクを開いたら、エージェントの CLI を動かすターミナルを足す
  $effect(() => {
    const pending = ui.pendingTerminal;
    if (!api || !pending || tasks.activeId !== pending.taskId) return;
    untrack(() => {
      ui.pendingTerminal = null;
      openAnotherPanel(api!, 'terminal', pending.taskId, { extra: { command: pending.command } });
    });
  });
</script>

<!-- メニュー（⌄ など）はこの内側に収める（右パネルの上にはみ出さない） -->
<div bind:this={host} data-menu-boundary class="h-full w-full"></div>
