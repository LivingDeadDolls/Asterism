<script lang="ts">
  import { useApp } from '../../app/context';
  import type { FileNode } from '../../domain/files';
  import FileTreeNode from './FileTreeNode.svelte';

  /** 開いているワークツリーのファイル一覧（見出しやフォルダ名は出さない） */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks } = useApp();

  let nodes = $state<FileNode[]>([]);
  $effect(() => {
    const task = tasks.byId(taskId);
    if (task) void ports.files.tree(task).then((n) => (nodes = n));
  });
</script>

<div class="py-1.5 text-xs" role="tree" aria-label="ファイル">
  {#each nodes as node (node.path)}
    <FileTreeNode {node} depth={0} />
  {/each}
</div>
