<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import type { PanelKind } from '../../domain/config/types.gen';
  import { PANEL_TITLES } from '../../domain/panel';
  import PanelToggles from '../shell/PanelToggles.svelte';
  import { GroupCorner } from './group-corner.svelte';
  import { openPanel } from './layout-ops';
  import type { HeaderActionProps } from './SvelteHeaderActions';

  /**
   * タブの並びの右端。+ は新しいタブ、⌄ はこのグループのタブ一覧と操作。
   * 右パネルを閉じているときは、右上のグループにだけパネルの開閉アイコンも出す（ここが窓の右上になるため）。
   */
  let { group, dock }: HeaderActionProps = $props();
  const { tasks, ui } = useApp();
  // svelte-ignore state_referenced_locally
  const corner = new GroupCorner(group, dock);
  onDestroy(() => corner.dispose());

  const KINDS = Object.keys(PANEL_TITLES) as PanelKind[];
  // svelte-ignore state_referenced_locally
  const addItems: MenuItem[] = KINDS.map((kind) => ({
    label: PANEL_TITLES[kind],
    run: () => tasks.activeId && openPanel(dock, kind, tasks.activeId, group),
  }));
  // メニューを開いた時点のタブを出したいので、開くたびに作り直す（Menu は items を開いたときに読む）
  const listItems = (): MenuItem[] => [
    ...group.panels.map((p) => ({ label: `${p.api.isActive ? '● ' : ''}${p.title ?? p.id}`, run: () => p.api.setActive() })),
    { label: 'このグループのタブをすべて閉じる', run: () => [...group.panels].forEach((p) => p.api.close()) },
  ];
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<Menu label="新しいタブ" items={addItems} class={btn}>
  {#snippet button()}<Icon name="plus" size={14} />{/snippet}
</Menu>
<Menu label="タブの一覧" items={listItems} class={btn}>
  {#snippet button()}<Icon name="chevron-down" size={14} />{/snippet}
</Menu>
{#if !ui.rightOpen && corner.topRight}
  <div class="ml-1 border-l border-line pl-1"><PanelToggles /></div>
{/if}
