<script lang="ts">
  import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';

  /**
   * + は既定のターミナルを 1 つ足す。⌄ は VS Code の「新規作成」のようなメニュー。どちらもコマンドを呼ぶだけ。
   * group がなければ（タブを全部閉じたとき）新しいグループに開く。
   */
  let { group }: { dock: DockviewApi; group?: DockviewGroupPanel } = $props();
  const { config, commands } = useApp();

  const g = () => (group ? { group: group.id } : {});
  const terminal = (args: Record<string, unknown> = {}) => commands.run('terminal.new', { ...g(), ...args });

  // メニューを開くたびに作る（ターミナルの種類は設定で変わるため）
  const items = (): MenuItem[] => {
    const profiles = Object.keys(config.snapshot?.config.terminal.profiles ?? {});
    return [
      {
        label: '新しいターミナル',
        icon: 'terminal',
        submenu: [
          ...profiles.map((p): MenuItem => ({ label: p, icon: 'terminal', run: () => terminal({ profile: p }) })),
          'separator',
          { label: 'ターミナルを右に分割', icon: 'split-right', run: () => terminal({ direction: 'right' }) },
          { label: 'ターミナルを下に分割', icon: 'split-down', run: () => terminal({ direction: 'below' }) },
        ],
      },
      'separator',
      { label: 'Diff', icon: 'diff', run: () => commands.run('panel.openDiff', g()) },
      'separator',
      { label: 'ターミナルの設定...', icon: 'gear', run: () => commands.run('settings.open', { category: 'terminal' }) },
    ];
  };
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<button class={btn} aria-label="ターミナルを追加" title="ターミナルを追加" onclick={() => terminal()}>
  <Icon name="plus" size={14} />
</button>
<Menu label="新規作成" {items} class={btn} placement="below-end" subPlacement="left-start">
  {#snippet button()}<Icon name="chevron-down" size={14} />{/snippet}
</Menu>
