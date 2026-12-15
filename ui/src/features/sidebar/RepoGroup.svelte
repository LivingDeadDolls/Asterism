<script lang="ts">
  import { useApp } from '../../app/context';
  import type { RepoRef, Task } from '../../domain/task';
  import TaskRow from './TaskRow.svelte';

  let { repo, list }: { repo: RepoRef; list: Task[] } = $props();
  const { ports, tasks, config } = useApp();

  let open = $state(true);
  let icon = $state<string | null>(null);

  // 設定ファイルが変わったら（project.icon の指定が変わったかもしれないので）取り直す
  $effect(() => {
    void config.snapshot;
    void ports.repoIcon.icon(repo).then((url) => (icon = url));
  });
</script>

<button
  class="mt-3 mb-1 flex w-full items-center gap-1.5 rounded px-2 py-0.5 text-left text-xs font-semibold text-muted hover:text-fg"
  aria-expanded={open}
  onclick={() => (open = !open)}
>
  {#if icon}<img src={icon} alt="" class="size-3.5 shrink-0 rounded-sm object-contain" />{/if}
  <span class="truncate">{repo.name}</span>
  <span class="inline-block text-sm leading-none transition-transform {open ? 'rotate-90' : ''}" aria-hidden="true">▸</span>
</button>
{#if open}
  {#each list as task (task.id)}
    <TaskRow {task} index={tasks.list.indexOf(task) + 1} />
  {/each}
{/if}
