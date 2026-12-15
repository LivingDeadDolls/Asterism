<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useApp } from '../../app/context';
  import { GroupCorner } from './group-corner.svelte';
  import type { HeaderActionProps } from './SvelteHeaderActions';

  /** 左サイドバーを閉じたとき、左上のグループのタブ列の左に信号機ボタン分の空きを作る（窓のドラッグ領域） */
  let { group, dock }: HeaderActionProps = $props();
  const { ui } = useApp();
  // svelte-ignore state_referenced_locally
  const corner = new GroupCorner(group, dock);
  onDestroy(() => corner.dispose());
</script>

{#if !ui.leftOpen && corner.topLeft}
  <div data-tauri-drag-region class="h-full w-[76px]"></div>
{/if}
