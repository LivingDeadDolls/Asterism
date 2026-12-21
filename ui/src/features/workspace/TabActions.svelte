<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { HeaderActionProps } from './SvelteHeaderActions';
  import TabActionButtons from './TabActionButtons.svelte';
  import TabCountButton from './TabCountButton.svelte';
  import { TabsOverflow } from './tabs-overflow.svelte';

  /**
   * 最後のタブのすぐ右（dockview の left actions。タブの増減に合わせて左右に動く）に置く + と ⌄。
   * タブが入りきらないときは、タブの並びが縮んでここが列の右端に止まり、+ の左にタブ数のボタンを出す。
   */
  let { group, dock }: HeaderActionProps = $props();
  // svelte-ignore state_referenced_locally
  const overflow = new TabsOverflow(group);
  onDestroy(() => overflow.dispose());
</script>

{#if overflow.overflowing}<TabCountButton {group} count={overflow.count} />{/if}
<TabActionButtons {dock} {group} />
