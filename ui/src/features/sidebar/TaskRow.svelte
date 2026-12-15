<script lang="ts">
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { countChanges } from '../../domain/diff';
  import type { Task } from '../../domain/task';
  import StatusDot from './StatusDot.svelte';

  /**
   * タスクのカード。1 件ずつ角丸の背景を付ける。
   * 1 行目: 状態の点とタスク名（2 行まで折り返す）。2 行目: 小さい文字で承認待ちの印・変更行数・ショートカット。
   * 右上の ⋯ はマウスを乗せたときと選択中だけ出す。
   */
  let { task, index }: { task: Task; index: number | null } = $props();
  const { tasks, sessions, ports } = useApp();

  const session = $derived(sessions.get(task.id));
  const active = $derived(tasks.activeId === task.id);
  const done = $derived(tasks.isDone(task.id));
  const status = $derived(session?.status ?? 'idle');

  let changes = $state<{ add: number; del: number } | null>(null);
  $effect(() => {
    void ports.diff.diff(task).then((files) => {
      const c = files.map(countChanges).reduce((a, b) => ({ add: a.add + b.add, del: a.del + b.del }), { add: 0, del: 0 });
      changes = c.add || c.del ? c : null;
    });
  });
  const shortcut = $derived(index !== null && index <= 9 ? `⌘${index}` : null);
  const hasMeta = $derived(status === 'waiting' || !!changes || !!shortcut);

  const menu: MenuItem[] = $derived([
    done
      ? { label: '元に戻す', icon: 'undo', run: () => tasks.setDone(task.id, false) }
      : { label: '対応済みにする', icon: 'check', run: () => tasks.setDone(task.id, true) },
  ]);
</script>

<div
  class="group/task relative mb-1 ml-5 rounded-lg border transition-colors {active
    ? 'border-line bg-raised text-fg'
    : 'border-transparent bg-raised/35 text-fg/80 hover:bg-raised/70 hover:text-fg'}"
>
  <button class="flex w-full flex-col gap-1 px-2.5 py-2 pr-7 text-left" title="{task.title}（{task.slug}）" onclick={() => tasks.focus(task.id)}>
    <span class="flex items-start gap-2">
      <!-- 点を 1 行目の文字の高さの真ん中にそろえる -->
      <span class="mt-[3px]"><StatusDot {status} /></span>
      <span class="line-clamp-2 min-w-0 flex-1 text-[13px] leading-snug break-words {done ? 'line-through decoration-muted/60' : ''}">{task.title}</span>
    </span>
    {#if hasMeta}
      <span class="flex items-center gap-2 pl-[22px] font-mono text-[10px] leading-4 text-muted">
        {#if status === 'waiting'}<span class="rounded-full bg-warn/15 px-1.5 font-sans font-semibold text-warn">承認待ち</span>{/if}
        {#if changes}<span class="tabular-nums"><span class="text-ok">+{changes.add}</span> <span class="text-err">−{changes.del}</span></span>{/if}
        {#if shortcut}<span class="ml-auto">{shortcut}</span>{/if}
      </span>
    {/if}
  </button>
  <div class="absolute top-1.5 right-1.5 {active ? '' : 'opacity-0 group-hover/task:opacity-100 focus-within:opacity-100'}">
    <Menu label="{task.title} のメニュー" items={menu} class="grid size-5 place-items-center rounded text-muted hover:text-fg">
      {#snippet button()}<Icon name="more" size={14} />{/snippet}
    </Menu>
  </div>
</div>
