<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useApp } from '../../app/context';
  import { GroupCorner } from './group-corner.svelte';
  import type { HeaderActionProps } from './SvelteHeaderActions';
  import TrafficLightSpacer from './TrafficLightSpacer.svelte';

  /** サイドバーを閉じたとき、左上のグループのタブ列の左に、信号機ボタン分の空きを出す */
  let { group, dock }: HeaderActionProps = $props();
  const { ui } = useApp();
  // svelte-ignore state_referenced_locally
  const corner = new GroupCorner(group, dock);
  onDestroy(() => corner.dispose());
</script>

{#if !ui.sidebarOpen && corner.topLeft}<TrafficLightSpacer />{/if}
