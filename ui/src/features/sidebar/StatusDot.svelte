<script lang="ts">
  import type { TaskStatus } from '../../domain/task';

  let { status }: { status: TaskStatus } = $props();

  const color: Record<TaskStatus, string> = {
    idle: 'bg-muted',
    running: 'bg-info animate-pulse',
    waiting: 'bg-warn',
    done: 'bg-ok',
    error: 'bg-err',
  };
  const label: Record<TaskStatus, string> = {
    idle: '待機中',
    running: '実行中',
    waiting: '承認待ち',
    done: '完了',
    error: 'エラー',
  };
</script>

<span class="inline-block size-2 shrink-0 rounded-full {color[status]}" title={label[status]} aria-label={label[status]}></span>
