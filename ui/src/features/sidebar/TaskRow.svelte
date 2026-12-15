<script lang="ts">
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { countChanges } from '../../domain/diff';
  import type { Task } from '../../domain/task';
  import StatusDot from './StatusDot.svelte';

  /**
   * タスクの 1 行（高さ 28px）。並び: [状態] タイトル …… [右端]
   * 右端は 1 か所を使い回す（既存の OSS と同じ）: 承認待ち → 差分（+N −M）→ ⌘N の順に 1 つだけ。
   * マウスを乗せる・選択中のときは右端を ⋯ に入れ替える（行の幅は動かない）。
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

  const menu: MenuItem[] = $derived([
    done
      ? { label: '元に戻す', icon: 'undo', run: () => tasks.setDone(task.id, false) }
      : { label: '対応済みにする', icon: 'check', run: () => tasks.setDone(task.id, true) },
  ]);
</script>

<div class="group/task flex h-7 items-center rounded-md pr-1 {active ? 'bg-raised text-fg' : 'text-fg/75 hover:bg-raised/60 hover:text-fg'}">
  <button class="flex h-full min-w-0 flex-1 items-center gap-2 pl-6 text-left text-[13px]" title="{task.title}（{task.slug}）" onclick={() => tasks.focus(task.id)}>
    <StatusDot {status} />
    <span class="min-w-0 flex-1 truncate {done ? 'line-through decoration-muted/60' : ''}">{task.title}</span>
  </button>
  <!-- 右端の 1 か所。優先順: 承認待ち → 差分 → ⌘N。マウスを乗せる・選択中は ⋯ に入れ替える -->
  <div class="grid shrink-0 place-items-end pl-1">
    <span class="col-start-1 row-start-1 flex h-5 items-center whitespace-nowrap {active ? 'invisible' : 'group-hover/task:invisible group-focus-within/task:invisible'}">
      {#if status === 'waiting'}
        <span class="rounded-full bg-warn/15 px-1.5 text-[10px] leading-4 font-semibold text-warn">承認待ち</span>
      {:else if changes}
        <span class="font-mono text-[10px] tabular-nums"><span class="text-ok">+{changes.add}</span> <span class="text-err">−{changes.del}</span></span>
      {:else if index !== null && index <= 9}
        <span class="font-mono text-[10px] text-muted">⌘{index}</span>
      {/if}
    </span>
    <span class="col-start-1 row-start-1 {active ? '' : 'invisible group-hover/task:visible group-focus-within/task:visible'}">
      <Menu label="{task.title} のメニュー" items={menu} class="grid size-5 place-items-center rounded text-muted hover:text-fg">
        {#snippet button()}<Icon name="more" size={14} />{/snippet}
      </Menu>
    </span>
  </div>
</div>
