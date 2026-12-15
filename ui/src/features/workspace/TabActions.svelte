<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useApp } from '../../app/context';
  import PanelToggles from '../shell/PanelToggles.svelte';
  import { GroupCorner } from './group-corner.svelte';
  import type { HeaderActionProps } from './SvelteHeaderActions';
  import TabActionButtons from './TabActionButtons.svelte';
  import TabCountButton from './TabCountButton.svelte';
  import { TabsOverflow } from './tabs-overflow.svelte';

  /**
   * タブの並びの右端（常に表示）。タブが入りきらないときは、先頭にタブ数のボタンを出す。
   * 右パネルを閉じているときは、右上のグループにだけパネルの開閉アイコンも出す（ここが窓の右上になるため）。
   */
  let { group, dock }: HeaderActionProps = $props();
  const { ui } = useApp();
  // svelte-ignore state_referenced_locally
  const corner = new GroupCorner(group, dock);
  // svelte-ignore state_referenced_locally
  const overflow = new TabsOverflow(group);
  onDestroy(() => {
    corner.dispose();
    overflow.dispose();
  });
</script>

{#if overflow.overflowing}<TabCountButton {group} count={overflow.count} />{/if}
<TabActionButtons {dock} {group} />
{#if !ui.rightOpen && corner.topRight}
  <div class="ml-1 border-l border-line pl-1"><PanelToggles /></div>
{/if}
