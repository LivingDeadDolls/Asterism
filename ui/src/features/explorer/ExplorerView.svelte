<script lang="ts">
  import { useApp } from '../../app/context';
  import type { FileNode } from '../../domain/files';
  import FileTreeNode from './FileTreeNode.svelte';

  /** 開いているワークツリーのファイル一覧（見出しやフォルダ名は出さない） */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks, sessions, ui } = useApp();

  let nodes = $state<FileNode[]>([]);
  // 本物の作業ツリーがあるか（見本のタスク・ブラウザ版では、右クリックのメニューで変える操作を押せなくする）
  let writable = $state(false);
  let error = $state<string | null>(null);
  // エージェントのターンが終わったとき・コミットしたとき・右クリックで作った・名前を変えた・消したときに読み直す
  const finished = $derived(sessions.get(taskId)?.finished ?? null);
  $effect(() => {
    const task = tasks.byId(taskId);
    void finished;
    void ui.scmChanged;
    void tasks.worktreeEpochs[taskId]; // 関連付け直したら（CLI の worktree.attach でも）読み直す
    if (!task) return;
    let stale = false;
    Promise.all([ports.files.tree(task), ports.files.root(task)]).then(
      ([n, root]) => {
        if (stale) return;
        nodes = n;
        writable = root !== null;
        error = null;
      },
      (e: unknown) => {
        if (stale) return;
        nodes = [];
        writable = false;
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
    <p class="px-3 py-1 text-muted">ファイルの一覧を読み込めません: {error}</p>
  {/if}
  {#each nodes as node (node.path)}
    <FileTreeNode {node} depth={0} {writable} />
  {/each}
</div>
