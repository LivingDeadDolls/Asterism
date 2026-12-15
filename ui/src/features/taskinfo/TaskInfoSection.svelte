<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { TaskInfo } from '../../domain/task-info';

  /** VS Code のアウトラインのような、折りたためる区画。開いているタスクがどこで動いているかを出す */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks } = useApp();

  let open = $state(true);
  let info = $state<TaskInfo | null>(null);
  $effect(() => {
    const task = tasks.byId(taskId);
    if (task) void ports.taskInfo.info(task).then((i) => (info = i));
  });
</script>

<section class="shrink-0 border-t border-line">
  <button class="flex w-full items-center gap-1 px-2 py-1.5 text-[11px] font-semibold tracking-wide text-muted hover:text-fg" aria-expanded={open} onclick={() => (open = !open)}>
    <span class="transition-transform {open ? 'rotate-90' : ''}"><Icon name="chevron-right" size={12} /></span>
    タスクの情報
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
  {/if}
</section>
