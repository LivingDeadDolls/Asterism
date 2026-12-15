<script lang="ts">
  import { useApp } from '../../app/context';
  import FileIcon from '../../components/icons/FileIcon.svelte';
  import type { FileNode } from '../../domain/files';
  import FileTreeNode from './FileTreeNode.svelte';

  /** 開いているワークツリーのファイル一覧。一番上にワークツリーのフォルダ名（マウスを乗せると完全なパス） */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks } = useApp();

  let nodes = $state<FileNode[]>([]);
  let root = $state<string | null>(null);
  $effect(() => {
    const task = tasks.byId(taskId);
    if (!task) return;
    void ports.files.tree(task).then((n) => (nodes = n));
    void ports.taskInfo.info(task).then((i) => (root = i.location));
  });
  const folderName = $derived(root ? root.replace(/\/+$/, '').split('/').pop() || root : '');
</script>

<div class="py-1 text-xs">
  {#if root}
    <div class="flex items-center gap-1.5 px-2 py-1 font-semibold" title={root}>
      <FileIcon name={folderName} folder open size={15} />
      <span class="truncate">{folderName}</span>
    </div>
  {/if}
  <div role="tree" aria-label={folderName || 'ファイル'}>
    {#each nodes as node (node.path)}
      <FileTreeNode {node} depth={1} />
    {/each}
  </div>
</div>
