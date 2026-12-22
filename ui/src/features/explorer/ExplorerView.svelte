<script lang="ts">
  import { useApp } from '../../app/context';
  import type { FileNode } from '../../domain/files';
  import FileTreeNode from './FileTreeNode.svelte';

  /** 開いているワークツリーのファイル一覧（見出しやフォルダ名は出さない） */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks, sessions, ui } = useApp();

  let nodes = $state<FileNode[]>([]);
  let error = $state<string | null>(null);
  // エージェントのターンが終わったとき・コミットしたときに読み直す（ファイルが増えたり消えたりする）
  const finished = $derived(sessions.get(taskId)?.finished ?? null);
  $effect(() => {
    const task = tasks.byId(taskId);
    void finished;
    void ui.scmChanged;
    if (!task) return;
    let stale = false;
    ports.files.tree(task).then(
      (n) => {
        if (stale) return;
        nodes = n;
        error = null;
      },
      (e: unknown) => {
        if (stale) return;
        nodes = [];
        error = e instanceof Error ? e.message : String(e);
      },
    );
    return () => {
      stale = true;
    };
  });
</script>

<div class="py-1.5 text-xs" role="tree" aria-label="ファイル">
  {#if error}
    <p class="px-3 py-1 text-muted">ファイルの一覧を読めません: {error}</p>
  {/if}
  {#each nodes as node (node.path)}
    <FileTreeNode {node} depth={0} />
  {/each}
</div>
