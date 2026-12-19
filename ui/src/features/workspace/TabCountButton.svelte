<script lang="ts">
  import type { DockviewGroupPanel } from 'dockview-core';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import type { PanelParams } from '../../domain/panel';
  import { PANEL_ICONS } from './panel-icons';

  /**
   * タブが入りきらないときに出す、スマホのブラウザのタブボタンのような「角丸の四角に開いているタブの数」。
   * 押すとこのグループのタブの一覧を出す。選ぶとそのタブに切り替わり、行の × で閉じられる（一覧は開いたまま）。
   * 動いている途中のタブを閉じるときの確認は、tab.close コマンドが出す。
   */
  let { group, count }: { group: DockviewGroupPanel; count: number } = $props();
  const { commands } = useApp();

  // コマンドの実行は次の瞬間なので、閉じ終わってから一覧を作り直す
  const afterRun = (refresh: () => void) => void Promise.resolve().then(() => Promise.resolve()).then(refresh);

  // 開くたびに今のタブで作る（タブは増減するため）
  const items = (): MenuItem[] =>
    group.panels.map((p) => ({
      label: p.title ?? p.id,
      icon: PANEL_ICONS[(p.params as PanelParams | undefined)?.kind ?? 'chat'],
      checked: p.api.isActive,
      checkedIcon: 'eye',
      run: () => commands.run('tab.focus', { panel: p.id }),
      trailing: {
        label: '閉じる',
        icon: 'close',
        run: (refresh) => {
          commands.run('tab.close', { panel: p.id });
          afterRun(refresh);
        },
      },
    }));
</script>

<Menu label="開いているタブ（{count}）" {items} class="ml-1 grid place-items-center rounded p-1 text-muted hover:bg-raised hover:text-fg" placement="below-end">
  {#snippet button()}
    <span class="grid h-4 min-w-4 place-items-center rounded-[4px] border-[1.5px] border-current px-0.5 text-[9px] leading-none font-semibold tabular-nums">{count}</span>
  {/snippet}
</Menu>
