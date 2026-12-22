<script lang="ts">
  import { untrack } from 'svelte';
  import FileIcon from '../../components/icons/FileIcon.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import type { FileNode } from '../../domain/files';
  import { useApp } from '../../app/context';
  import FileTreeNode from './FileTreeNode.svelte';

  let { node, depth }: { node: FileNode; depth: number } = $props();
  // 開き具合の初期値だけ depth で決め、あとは利用者の操作に任せる
  let open = $state(untrack(() => depth === 0)); // 一番上の階層のフォルダだけ初めから開いておく
  const isDir = $derived(!!node.children);
  const { commands } = useApp();
</script>

<button
  role="treeitem"
  aria-expanded={isDir ? open : undefined}
  aria-selected="false"
  class="flex w-full items-center gap-1.5 py-0.5 pr-2 text-left text-muted hover:bg-raised hover:text-fg"
  style:padding-left={`${6 + depth * 12}px`}
  onclick={() => (isDir ? (open = !open) : commands.run('file.open', { path: node.path }))}
>
  <!-- フォルダの開閉の印。ファイルは同じ幅を空けて、アイコンの位置をそろえる -->
  <span class="inline-grid w-3 place-items-center transition-transform {isDir && open ? 'rotate-90' : ''}" aria-hidden="true">
    {#if isDir}<Icon name="chevron-right" size={11} />{/if}
  </span>
  <FileIcon name={node.name} folder={isDir} {open} size={15} />
  <span class="truncate {isDir ? 'text-fg' : ''}">{node.name}</span>
</button>
{#if isDir && open}
  {#each node.children ?? [] as child (child.path)}
    <FileTreeNode node={child} depth={depth + 1} />
  {/each}
{/if}
