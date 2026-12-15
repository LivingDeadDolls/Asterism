<script lang="ts">
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task } from '../../domain/task';
  import TaskRow from './TaskRow.svelte';

  /** プロジェクトのタスク一覧の一番下の「対応済み（件数）」。初めは閉じておき、押すと中のタスクを出す */
  let { tasks, forceOpen }: { tasks: Task[]; forceOpen: boolean } = $props();

  let open = $state(false);
  const shown = $derived(open || forceOpen);
</script>

{#if tasks.length}
  <button class="flex w-full items-center gap-1.5 rounded-md px-2 py-1 text-left text-[11px] text-muted hover:bg-raised/60 hover:text-fg" aria-expanded={shown} onclick={() => (open = !open)}>
    <span class="transition-transform {shown ? 'rotate-90' : ''}"><Icon name="chevron-right" size={11} /></span>
    対応済み（{tasks.length}）
  </button>
  {#if shown}
    <div class="pl-2">
      {#each tasks as task (task.id)}
        <TaskRow {task} index={null} />
      {/each}
    </div>
  {/if}
{/if}
