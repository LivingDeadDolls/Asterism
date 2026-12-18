<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task } from '../../domain/task';
  import TaskRow from './TaskRow.svelte';

  /** プロジェクトのタスク一覧の一番下の「対応済み（件数）」。初めに閉じておくかは設定 layout.sidebar.done_collapsed。押すと開け閉めする */
  let { project, tasks, forceOpen }: { project: string; tasks: Task[]; forceOpen: boolean } = $props();
  const { ui, commands } = useApp();

  const open = $derived(ui.doneOpen(project));
  const shown = $derived(open || forceOpen);
</script>

{#if tasks.length}
  <button class="mb-1 ml-5 flex h-7 w-[calc(100%-1.25rem)] items-center gap-2 rounded-lg px-2.5 text-left text-[11px] text-muted hover:bg-raised/60 hover:text-fg" aria-expanded={shown} onclick={() => commands.run('project.toggleDoneTasks', { project })}>
    <span class="transition-transform {shown ? 'rotate-90' : ''}"><Icon name="chevron-right" size={11} /></span>
    対応済み（{tasks.length}）
  </button>
  {#if shown}
    <div>
      {#each tasks as task (task.id)}
        <TaskRow {task} />
      {/each}
    </div>
  {/if}
{/if}
