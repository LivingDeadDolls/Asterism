<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { TaskInfo } from '../../domain/task-info';
  import type { WorktreeStatus } from '../../domain/worktree-status';
  import CleanupDialog from './CleanupDialog.svelte';

  /**
   * VS Code のアウトラインのような、折りたためる「情報」の区画。開いている作業場所がどこで動いているかを出す。
   * タスクのとき（ワークツリーが main でないとき）は、ワークツリーとローカルブランチを消すボタンも出す。
   */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks } = useApp();

  let open = $state(true);
  let info = $state<TaskInfo | null>(null);
  let status = $state<WorktreeStatus | null>(null);
  let confirming = $state<'worktree' | 'branch' | null>(null);

  const task = $derived(tasks.byId(taskId));
  // プロジェクトそのもの（main）と、git なしのプロジェクトのタスクでは片付けるものがない
  const cleanable = $derived(!!task && task.kind !== 'repo' && task.repo.git !== false);

  async function load() {
    if (!task) return;
    info = await ports.taskInfo.info(task);
    status = cleanable ? await ports.worktrees.status(task) : null;
  }
  $effect(() => {
    void load();
  });

  const btn = 'flex items-center gap-1.5 rounded-md border border-line px-2 py-1 text-[11px] text-muted hover:border-err/60 hover:text-err';
</script>

<section class="shrink-0 border-t border-line">
  <button class="flex w-full items-center gap-1 px-2 py-1.5 text-[11px] font-semibold tracking-wide text-muted hover:text-fg" aria-expanded={open} onclick={() => (open = !open)}>
    <span class="transition-transform {open ? 'rotate-90' : ''}"><Icon name="chevron-right" size={12} /></span>
    情報
  </button>
  {#if open && info}
    <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 px-3 pb-2.5 text-xs">
      <dt class="text-muted">ブランチ</dt>
      <dd class="min-w-0 truncate font-mono" title={info.branch}>{info.branch}</dd>
      <dt class="text-muted">ワークツリー</dt>
      <dd class="min-w-0 truncate font-mono" title={info.worktree}>{info.worktree}</dd>
      <dt class="text-muted">場所</dt>
      <!-- 長いパスは先頭を省いて末尾（フォルダ名）を見せる -->
      <dd class="min-w-0 truncate font-mono [direction:rtl] text-left" title={info.location}><bdi>{info.location}</bdi></dd>
      <dt class="text-muted">マシン</dt>
      <dd class="min-w-0 truncate">{info.machine.name}<span class="text-muted">（{info.machine.kind === 'local' ? 'ローカル' : 'リモート'}）</span></dd>
    </dl>
    {#if status && (status.worktreeExists || status.branchExists)}
      <div class="flex flex-wrap gap-1.5 px-3 pb-3">
        {#if status.worktreeExists}
          <button class={btn} onclick={() => (confirming = 'worktree')}><Icon name="trash" size={12} />ワークツリーを削除</button>
        {/if}
        {#if status.branchExists}
          <button class={btn} onclick={() => (confirming = 'branch')}><Icon name="trash" size={12} />ローカルブランチを削除</button>
        {/if}
      </div>
    {/if}
  {/if}
</section>
{#if confirming && task && info && status}
  <CleanupDialog {task} target={confirming} {info} {status} onDone={() => void load()} onClose={() => (confirming = null)} />
{/if}
