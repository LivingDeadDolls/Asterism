<script lang="ts">
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task } from '../../domain/task';
  import StatusDot from './StatusDot.svelte';

  /** タスクの 1 行。⋯ のメニューで対応済みにする・元に戻す。番号（⌘N）は対応済みでないタスクにだけ付く */
  let { task, index }: { task: Task; index: number | null } = $props();
  const { tasks, sessions } = useApp();

  const session = $derived(sessions.get(task.id));
  const active = $derived(tasks.activeId === task.id);
  const done = $derived(tasks.isDone(task.id));
  const menu: MenuItem[] = $derived([
    done
      ? { label: '元に戻す', icon: 'undo', run: () => tasks.setDone(task.id, false) }
      : { label: '対応済みにする', icon: 'check', run: () => tasks.setDone(task.id, true) },
  ]);
</script>

<div class="group/task flex items-center rounded-md {active ? 'bg-raised text-fg' : 'text-muted hover:bg-raised/60'}">
  <button class="flex min-w-0 flex-1 items-center gap-2 py-1.5 pl-2 text-left" onclick={() => tasks.focus(task.id)}>
    <StatusDot status={session?.status ?? 'idle'} />
    <span class="min-w-0 flex-1 truncate {done ? 'line-through decoration-muted/60' : ''}">{task.slug}</span>
    {#if session?.pending}
      <span class="rounded-full bg-warn px-1.5 text-[10px] font-semibold text-bg">{session.pending}</span>
    {/if}
    {#if index !== null && index <= 9}<span class="text-[10px] text-muted group-hover/task:hidden">⌘{index}</span>{/if}
  </button>
  <!-- ⋯ はマウスを乗せたとき・選択中だけ見せる（行を静かに保つ） -->
  <div class="pr-1 {active ? '' : 'opacity-0 group-hover/task:opacity-100 focus-within:opacity-100'}">
    <Menu label="{task.slug} のメニュー" items={menu} class="rounded p-0.5 text-muted hover:bg-raised hover:text-fg">
      {#snippet button()}<Icon name="more" size={14} />{/snippet}
    </Menu>
  </div>
</div>
