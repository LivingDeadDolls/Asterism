<script lang="ts">
  import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
  import { configMenu } from '../../app/config-menu';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';

  /**
   * + は既定のターミナルを 1 つ足す。⌄ は VS Code の「新規作成」のようなメニューで、中身は設定 layout.menus.tab_new。どちらもコマンドを呼ぶだけ。
   * group がなければ（タブを全部閉じたとき）新しいグループに開く。
   */
  let { group }: { dock: DockviewApi; group?: DockviewGroupPanel } = $props();
  const { config, commands } = useApp();

  const g = () => (group ? { group: group.id } : {});
  const terminal = (args: Record<string, unknown> = {}) => commands.run('terminal.new', { ...g(), ...args });

  // メニューを開くたびに、設定 layout.menus.tab_new から作る（ターミナルの種類や when が変わるため）
  const items = (): MenuItem[] => configMenu(commands, config.snapshot?.config.layout.menus.tab_new ?? [], commands.currentContext(), g());
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<button class={btn} aria-label="ターミナルを追加" title="ターミナルを追加" onclick={() => terminal()}>
  <Icon name="plus" size={14} />
</button>
<Menu label="新規作成" {items} class={btn} placement="below-end" subPlacement="left-start">
  {#snippet button()}<Icon name="chevron-down" size={14} />{/snippet}
</Menu>
