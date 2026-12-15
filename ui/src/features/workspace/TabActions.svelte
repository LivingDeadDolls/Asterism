<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useApp } from '../../app/context';
  import PanelToggles from '../shell/PanelToggles.svelte';
  import { GroupCorner } from './group-corner.svelte';
  import type { HeaderActionProps } from './SvelteHeaderActions';
  import TabActionButtons from './TabActionButtons.svelte';

  /**
   * タブの並びの右端（常に表示）。
   * 右パネルを閉じているときは、右上のグループにだけパネルの開閉アイコンも出す（ここが窓の右上になるため）。
   */
  let { group, dock }: HeaderActionProps = $props();
  const { ui } = useApp();
  // svelte-ignore state_referenced_locally
  const corner = new GroupCorner(group, dock);
  onDestroy(() => corner.dispose());
</script>

<TabActionButtons {dock} {group} />
{#if !ui.rightOpen && corner.topRight}
  <div class="ml-1 border-l border-line pl-1"><PanelToggles /></div>
{/if}
