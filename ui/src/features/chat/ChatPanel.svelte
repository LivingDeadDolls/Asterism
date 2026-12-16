<script lang="ts">
  import { useApp } from '../../app/context';
  import type { PanelParams } from '../../domain/panel';
  import Composer from './Composer.svelte';
  import Timeline from './Timeline.svelte';

  let { taskId }: PanelParams = $props();
  const { sessions, tasks } = useApp();

  const session = $derived(sessions.get(taskId));
  const task = $derived(tasks.byId(taskId));
</script>

<div class="flex h-full flex-col bg-panel">
  {#if session && task}
    <Timeline {session} {taskId} />
    <Composer {task} onSend={(text) => sessions.send(taskId, text)} onCancel={sessions.canCancel(taskId) ? () => sessions.cancel(taskId) : null} />
  {:else if task?.launch?.preparing}
    <!-- 作成の途中で権限を書けなかったタスク。確かめてから利用者が始める（自動では始めない） -->
    <div class="flex flex-col items-start gap-2 p-4 text-xs text-muted">
      <p>権限の設定が済んでいないので、このチャットはまだ始めていません。タスクの設定で承認モードを確かめてから始めてください。</p>
      <button class="rounded border border-line px-2 py-0.5 text-fg" onclick={() => { const { preparing: _, ...ready } = task.launch!; void tasks.setLaunch(taskId, ready); }}>始める</button>
    </div>
  {:else}
    <div class="p-4 text-muted">セッションがありません</div>
  {/if}
</div>
