<script lang="ts">
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { countChanges } from '../../domain/diff';
  import type { Task } from '../../domain/task';
  import StatusDot from './StatusDot.svelte';

  /**
   * タスクのカード。1 件ずつ角丸の背景を付ける。
   * 1 行目: 状態の点とタスク名（1 行。収まらないときは設定 appearance.task_title_overflow に従って省略かスライド）。
   * 2 行目: 小さい文字で Issue・紐付いたブランチ・承認待ちの印・変更行数（⌘N のキー操作は残すが、表示はしない）。
   * 右上の ⋯ はマウスを乗せたときと選択中だけ出す。
   */
  let { task }: { task: Task } = $props();
  const { tasks, sessions, ports, config } = useApp();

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
  const issues = $derived(task.issues ?? []);
  const branches = $derived(issues.flatMap((i) => i.branches ?? []));
  const hasMeta = $derived(status === 'waiting' || !!changes || issues.length > 0);

  // スライド: マウスを乗せている間、はみ出した分だけ左へ動かす（一定の速さに見えるよう長さで時間を変える）
  const slide = $derived(config.snapshot?.config.appearance.task_title_overflow === 'slide');
  let titleBox = $state<HTMLElement>();
  let shift = $state(0);
  const slideIn = () => {
    if (slide && titleBox) shift = Math.max(0, titleBox.scrollWidth - titleBox.clientWidth);
  };

  const menu: MenuItem[] = $derived([
    done
      ? { label: '元に戻す', icon: 'undo', run: () => tasks.setDone(task.id, false) }
      : { label: '対応済みにする', icon: 'check', run: () => tasks.setDone(task.id, true) },
  ]);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions （スライドの見た目のためだけのホバー） -->
<div
  onmouseenter={slideIn}
  onmouseleave={() => (shift = 0)}
  class="group/task relative mb-1 ml-5 rounded-lg border transition-colors {active
    ? 'border-line bg-raised text-fg'
    : 'border-transparent bg-raised/35 text-fg/80 hover:bg-raised/70 hover:text-fg'}"
>
  <button class="flex w-full flex-col gap-1 px-2.5 py-2 pr-7 text-left" title="{task.title}（{task.slug}）" onclick={() => tasks.focus(task.id)}>
    <span class="flex items-start gap-2">
      <!-- 点を 1 行目の文字の高さの真ん中にそろえる -->
      <span class="mt-[3px]"><StatusDot {status} /></span>
      <span bind:this={titleBox} class="min-w-0 flex-1 overflow-hidden text-[13px] leading-snug whitespace-nowrap">
        <span
          class="{slide ? 'inline-block' : 'block truncate'} transition-transform ease-linear {done ? 'line-through decoration-muted/60' : ''}"
          style="transform: translateX(-{shift}px); transition-duration: {shift ? shift * 25 : 150}ms">{task.title}</span
        >
      </span>
    </span>
    {#if hasMeta}
      <span class="flex items-center gap-2 pl-[22px] font-mono text-[10px] leading-4 text-muted">
        {#if issues.length}
          <span class="flex items-center gap-0.5" title={issues.map((i) => `#${i.number} ${i.title}`).join('\n')}>
            <Icon name="issue" size={12} />{#if issues.length > 1}<span class="tabular-nums">+{issues.length - 1}</span>{/if}
          </span>
        {/if}
        {#if branches.length}
          <span class="flex items-center gap-0.5" title={branches.join('\n')}>
            <Icon name="git" size={12} />{#if branches.length > 1}<span class="tabular-nums">+{branches.length - 1}</span>{/if}
          </span>
        {/if}
        {#if status === 'waiting'}<span class="rounded-full bg-warn/15 px-1.5 font-sans font-semibold text-warn">承認待ち</span>{/if}
        {#if changes}<span class="tabular-nums"><span class="text-ok">+{changes.add}</span> <span class="text-err">−{changes.del}</span></span>{/if}
      </span>
    {/if}
  </button>
  <div class="absolute top-1.5 right-1.5 {active ? '' : 'opacity-0 group-hover/task:opacity-100 focus-within:opacity-100'}">
    <Menu label="{task.title} のメニュー" items={menu} class="grid size-5 place-items-center rounded text-muted hover:text-fg">
      {#snippet button()}<Icon name="more" size={14} />{/snippet}
    </Menu>
  </div>
</div>
