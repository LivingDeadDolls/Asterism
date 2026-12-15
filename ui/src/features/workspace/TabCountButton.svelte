<script lang="ts">
  import type { DockviewGroupPanel } from 'dockview-core';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import type { PanelParams } from '../../domain/panel';
  import { PANEL_ICONS } from './panel-icons';

  /**
   * タブが入りきらないときに出す、スマホのブラウザのタブボタンのような「角丸の四角に開いているタブの数」。
   * 押すとこのグループのタブの一覧を出し、選ぶとそのタブに切り替わる。
   */
  let { group, count }: { group: DockviewGroupPanel; count: number } = $props();

  // 開くたびに今のタブで作る（タブは増減するため）
  const items = (): MenuItem[] =>
    group.panels.map((p) => ({
      label: `${p.title ?? p.id}${p.api.isActive ? '（表示中）' : ''}`,
      icon: PANEL_ICONS[(p.params as PanelParams | undefined)?.kind ?? 'chat'],
      run: () => p.api.setActive(),
    }));
</script>

<Menu label="開いているタブ（{count}）" {items} class="ml-1 grid place-items-center rounded p-1 text-muted hover:bg-raised hover:text-fg" placement="below-end">
  {#snippet button()}
    <span class="grid h-4 min-w-4 place-items-center rounded-[4px] border-[1.5px] border-current px-0.5 text-[9px] leading-none font-semibold tabular-nums">{count}</span>
  {/snippet}
</Menu>
