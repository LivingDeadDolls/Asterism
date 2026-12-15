<script lang="ts">
  import type { TaskStatus } from '../../domain/task';

  /**
   * タスクの状態を 1 つのしるしで出す（既存の OSS と同じ考え方: 承認待ち・エラーを目立たせ、実行中は回る輪）。
   * 承認待ち: 黄の点が波打つ / エラー: 赤の点 / 実行中: 青の回る輪 / 完了: 緑の点 / 待機中: 小さな灰色の点
   */
  let { status }: { status: TaskStatus } = $props();

  const label: Record<TaskStatus, string> = {
    idle: '待機中',
    running: '実行中',
    waiting: '承認待ち',
    done: '完了',
    error: 'エラー',
  };
</script>

<span class="relative grid size-3.5 shrink-0 place-items-center" role="img" title={label[status]} aria-label={label[status]}>
  {#if status === 'running'}
    <span class="size-2.5 animate-spin rounded-full border-[1.5px] border-info/30 border-t-info"></span>
  {:else if status === 'waiting'}
    <span class="absolute size-2 animate-ping rounded-full bg-warn/60"></span>
    <span class="size-2 rounded-full bg-warn"></span>
  {:else if status === 'error'}
    <span class="size-2 rounded-full bg-err"></span>
  {:else if status === 'done'}
    <span class="size-2 rounded-full bg-ok"></span>
  {:else}
    <span class="size-1.5 rounded-full bg-muted/60"></span>
  {/if}
</span>
