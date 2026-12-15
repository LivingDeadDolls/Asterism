<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import type { PanelKind } from '../../domain/config/types.gen';
  import { PANEL_TITLES } from '../../domain/panel';
  import PanelToggles from '../shell/PanelToggles.svelte';
  import { GroupCorner } from './group-corner.svelte';
  import { openAnotherPanel, openPanel } from './layout-ops';
  import type { HeaderActionProps } from './SvelteHeaderActions';

  /**
   * タブの並びの右端（常に表示）。+ は Terminal のタブを 1 つ足す。⌄ はタブの種類を選んで開く。
   * 右パネルを閉じているときは、右上のグループにだけパネルの開閉アイコンも出す（ここが窓の右上になるため）。
   */
  let { group, dock }: HeaderActionProps = $props();
  const { tasks, ui } = useApp();
  // svelte-ignore state_referenced_locally
  const corner = new GroupCorner(group, dock);
  onDestroy(() => corner.dispose());

  const KINDS = Object.keys(PANEL_TITLES) as PanelKind[];
  // svelte-ignore state_referenced_locally
  const kindItems: MenuItem[] = KINDS.map((kind) => ({
    label: PANEL_TITLES[kind],
    run: () => tasks.activeId && openPanel(dock, kind, tasks.activeId, group),
  }));
  const addTerminal = () => tasks.activeId && openAnotherPanel(dock, 'terminal', tasks.activeId, group);
  const btn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<button class={btn} aria-label="Terminal を追加" title="Terminal を追加" onclick={addTerminal}>
  <Icon name="plus" size={14} />
</button>
<Menu label="タブを開く" items={kindItems} class={btn}>
  {#snippet button()}<Icon name="chevron-down" size={14} />{/snippet}
</Menu>
{#if !ui.rightOpen && corner.topRight}
  <div class="ml-1 border-l border-line pl-1"><PanelToggles /></div>
{/if}
