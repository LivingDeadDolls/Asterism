<script lang="ts">
  import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { openAnotherPanel, openPanel, type AnotherPanelOptions } from './layout-ops';

  /**
   * + は既定のターミナルを 1 つ足す。⌄ は VS Code の「新規作成」のようなメニュー。
   * group がなければ（タブを全部閉じたとき）新しいグループに開く。
   */
  let { dock, group }: { dock: DockviewApi; group?: DockviewGroupPanel } = $props();
  const { tasks, config, ui } = useApp();

  const terminal = (opts: AnotherPanelOptions = {}) =>
    tasks.activeId && openAnotherPanel(dock, 'terminal', tasks.activeId, { group, ...opts });
  const defaultProfile = () => config.snapshot?.config.terminal.default_profile;

  // メニューを開くたびに作る（ターミナルの種類は設定で変わるため）
  const items = (): MenuItem[] => {
    const profiles = Object.keys(config.snapshot?.config.terminal.profiles ?? {});
    return [
      {
        label: '新しいターミナル',
        icon: 'terminal',
        submenu: [
          ...profiles.map((p): MenuItem => ({ label: p, icon: 'terminal', run: () => terminal({ extra: { profile: p } }) })),
          'separator',
          { label: 'ターミナルを右に分割', icon: 'split-right', run: () => terminal({ direction: 'right', extra: { profile: defaultProfile() } }) },
          { label: 'ターミナルを下に分割', icon: 'split-down', run: () => terminal({ direction: 'below', extra: { profile: defaultProfile() } }) },
        ],
      },
      'separator',
      { label: 'Diff', icon: 'diff', run: () => tasks.activeId && openPanel(dock, 'diff', tasks.activeId, group) },
      { label: 'Board', icon: 'board', run: () => tasks.activeId && openPanel(dock, 'board', tasks.activeId, group) },
      'separator',
      { label: 'ターミナルの設定...', icon: 'gear', run: () => ui.openSettings('terminal') },
    ];
  };
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<button class={btn} aria-label="ターミナルを追加" title="ターミナルを追加" onclick={() => terminal({ extra: { profile: defaultProfile() } })}>
  <Icon name="plus" size={14} />
</button>
<Menu label="新規作成" {items} class={btn}>
  {#snippet button()}<Icon name="chevron-down" size={14} />{/snippet}
</Menu>
