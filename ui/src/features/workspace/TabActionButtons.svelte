<script lang="ts">
  import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
  import { configMenu } from '../../app/config-menu';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { visibleRow } from '../../domain/launch-row';
  import { launchItems, launchKey } from './launch-items';

  /**
   * + は既定のターミナルを 1 つ足す。⌄ は VS Code の「新規作成」のようなメニュー。どちらもコマンドを呼ぶだけ。
   * ⌄ の一番上は、起動できるもの（Terminal・Diff・エージェントの CLI など）をアイコンで横 1 列に並べる（設定 layout.menus.tab_new_row。
   * この PC に入っていない CLI は出さない）。その下は設定 layout.menus.tab_new。
   * group がなければ（タブを全部閉じたとき）新しいグループに開く。
   */
  let { group }: { dock: DockviewApi; group?: DockviewGroupPanel } = $props();
  const app = useApp();
  const { config, commands } = app;

  const g = () => (group ? { group: group.id } : {});
  const terminal = (args: Record<string, unknown> = {}) => commands.run('terminal.new', { ...g(), ...args });

  // メニューを開くたびに作る（ターミナルの種類・when・入っている CLI が変わるため）
  const items = (): MenuItem[] => {
    const all = launchItems(app).filter((i) => i.installed);
    const byId = new Map(all.map((i) => [i.id, i]));
    const ids = visibleRow(
      all.map((i) => i.id),
      config.snapshot?.config.layout.menus.tab_new_row,
    );
    const row = ids.map((id) => {
      const i = byId.get(id)!;
      return { label: i.label, icon: i.icon, provider: i.provider, hint: launchKey(app, id) ?? undefined, run: () => void commands.run(id, g()) };
    });
    const rest = configMenu(commands, config.snapshot?.config.layout.menus.tab_new ?? [], commands.currentContext(), g());
    return row.length ? [{ row }, 'separator', ...rest] : rest;
  };
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<button class={btn} aria-label="ターミナルを追加" title="ターミナルを追加" onclick={() => terminal()}>
  <Icon name="plus" size={14} />
</button>
<Menu label="新規作成" {items} class={btn} placement="below-end">
  {#snippet button()}<Icon name="chevron-down" size={14} />{/snippet}
</Menu>
