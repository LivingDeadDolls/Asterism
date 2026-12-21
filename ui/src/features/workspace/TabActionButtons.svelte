<script lang="ts">
  import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
  import { configMenu } from '../../app/config-menu';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { launcherIcon, launchers, launchKey } from './launch-items';

  /**
   * + は既定のターミナルを 1 つ足す。⌄ は VS Code の「新規作成」のようなメニュー。どちらもコマンドを呼ぶだけ。
   * ⌄ の一番上は起動項目（設定 layout.menus.launchers。初めは空）をアイコンで横 1 列に並べる。その下は設定 layout.menus.tab_new。
   * group がなければ（タブを全部閉じたとき）新しいグループに開く。
   */
  let { group }: { dock: DockviewApi; group?: DockviewGroupPanel } = $props();
  const app = useApp();
  const { config, commands, tasks } = app;
  // タスクを開いていないときは、ターミナルもタブも開けない（コマンドの when が activeTask）
  const ready = $derived(!!tasks.activeId);

  const g = () => (group ? { group: group.id } : {});
  const terminal = (args: Record<string, unknown> = {}) => commands.run('terminal.new', { ...g(), ...args });

  // メニューを開くたびに作る（ターミナルの種類・when・起動項目が変わるため）。押すと launch.<id> を呼ぶ（登録は launcher-commands）
  const items = (): MenuItem[] => {
    const row = launchers(app)
      .filter((l) => !l.hidden && commands.get(`launch.${l.id}`))
      .map((l) => ({
        label: l.label,
        icon: launcherIcon(l),
        provider: (l.kind === 'command' && l.icon) || undefined,
        hint: launchKey(app, l.id) ?? undefined,
        run: () => void commands.run(`launch.${l.id}`, g()),
      }));
    const rest = configMenu(commands, config.snapshot?.config.layout.menus.tab_new ?? [], commands.currentContext(), g());
    return row.length ? [{ row }, 'separator', ...rest] : rest;
  };
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg disabled:opacity-40 disabled:hover:bg-transparent disabled:hover:text-muted';
</script>

<button class={btn} aria-label="新しいターミナル" title={ready ? '新しいターミナル' : 'タスクを選ぶと開けます'} disabled={!ready} onclick={() => terminal()}>
  <Icon name="plus" size={14} />
</button>
<Menu label="新規作成" {items} class={btn}>
  {#snippet button()}<Icon name="chevron-down" size={14} />{/snippet}
</Menu>
