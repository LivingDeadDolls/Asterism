<script lang="ts">
  import type { FileNode } from '../../domain/files';
  import { untrack } from 'svelte';
  import FileTreeNode from './FileTreeNode.svelte';

  let { node, depth }: { node: FileNode; depth: number } = $props();
  // 開き具合の初期値だけ depth で決め、あとは利用者の操作に任せる
  let open = $state(untrack(() => depth === 0));
  const isDir = $derived(!!node.children);
</script>

<button
  role="treeitem"
  aria-expanded={isDir ? open : undefined}
  aria-selected="false"
  class="flex w-full items-center gap-1 py-0.5 pr-2 text-left text-muted hover:bg-raised hover:text-fg"
  style:padding-left={`${8 + depth * 12}px`}
  onclick={() => isDir && (open = !open)}
>
  <span class="inline-block w-3 text-sm leading-none" aria-hidden="true">{isDir ? (open ? '▾' : '▸') : ''}</span>
  <span class="truncate {isDir ? 'text-fg' : ''}">{node.name}</span>
</button>
{#if isDir && open}
  {#each node.children ?? [] as child (child.path)}
    <FileTreeNode node={child} depth={depth + 1} />
  {/each}
{/if}
