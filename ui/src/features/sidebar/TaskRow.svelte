<script lang="ts" module>
  /** ドラッグでの並び替え。対応済みの一覧では渡さない（並び替えない） */
  export interface TaskDrag {
    /** ほかのカードを持ち上げていて、ここに落とせる */
    over: boolean;
    onStart: () => void;
    onEnd: () => void;
    onDrop: () => void;
  }
</script>

<script lang="ts">
  import { useApp } from '../../app/context';
  import ContextMenu from '../../components/ContextMenu.svelte';
  import type { MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { configContextOf, type Task } from '../../domain/task';
  import type { WorktreeStatus } from '../../domain/worktree-status';
  import MarkDoneDialog from './MarkDoneDialog.svelte';
  import StatusDot from './StatusDot.svelte';

  /**
   * タスクのカード。1 件ずつ角丸の背景を付ける。
   * 1 行目: 状態の点とタスク名（1 行。収まらないときは設定 appearance.task_title_overflow に従って省略かスライド）。
   * 2 行目: 小さい文字で Issue・紐付いたブランチ、右端に承認待ちの印（⌘N のキー操作は残すが、表示はしない）。
   * 右上のチェックはマウスを乗せたときだけ出し、押すと対応済みにする（対応済みなら元に戻す）。
   * 右クリックで「新しいウィンドウで開く」。別ウィンドウで開いているタスクを押すと、そのウィンドウを前に出す。
   */
  let { task, drag }: { task: Task; drag?: TaskDrag } = $props();
  const { tasks, sessions, ports, config } = useApp();

  const session = $derived(sessions.get(task.id));
  const active = $derived(tasks.activeId === task.id);
  const done = $derived(tasks.isDone(task.id));
  const status = $derived(session?.status ?? 'idle');

  const issues = $derived(task.issues ?? []);
  const branches = $derived(issues.flatMap((i) => i.branches ?? []));
  const hasMeta = $derived(status === 'waiting' || issues.length > 0);

  // スライド: マウスを乗せている間、はみ出した分だけ左へ動かす（一定の速さに見えるよう長さで時間を変える）
  const slide = $derived(config.snapshot?.config.appearance.task_title_overflow === 'slide');
  let titleBox = $state<HTMLElement>();
  let shift = $state(0);
  const slideIn = () => {
    if (slide && titleBox) shift = Math.max(0, titleBox.scrollWidth - titleBox.clientWidth);
  };

  let dropping = $state(false);
  let confirming = $state<{ status: WorktreeStatus; preselect: boolean } | null>(null);

  async function toggleDone() {
    if (done) return tasks.setDone(task.id, false);
    // 片付けの提案は設定 worktree.cleanup に従う（このタスクの階層の上書きまで見る）。片付けるものがあるときだけ確認を出す
    const cleanup = task.repo.git === false ? 'never' : (await ports.config.snapshot(configContextOf(task))).config.worktree.cleanup;
    const s = cleanup === 'never' ? null : await ports.worktrees.status(task);
    if (s && (s.worktreeExists || s.branchExists)) confirming = { status: s, preselect: cleanup === 'auto' };
    else tasks.setDone(task.id, true);
  }

  async function select() {
    if (await ports.windows.focusTask(task.id)) return;
    tasks.focus(task.id);
  }

  // VS Code の「新しいウィンドウに移動」のように、こちらでは開いたままにしない
  async function openInWindow() {
    await ports.windows.openTask(task);
    if (tasks.activeId === task.id) tasks.activeId = null;
  }

  let menuAt = $state<{ x: number; y: number } | null>(null);
  const menu: MenuItem[] = $derived([
    { label: '新しいウィンドウで開く', icon: 'new-window', run: () => void openInWindow() },
    'separator',
    done ? { label: '元に戻す', icon: 'undo', run: () => tasks.setDone(task.id, false) } : { label: '対応済みにする', icon: 'check', run: () => void toggleDone() },
  ]);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions （スライドとドラッグのためのマウス操作。キーボードでは ⌘1〜⌘9 とボタンで操作できる） -->
<div
  draggable={drag ? 'true' : undefined}
  onmouseenter={slideIn}
  onmouseleave={() => (shift = 0)}
  oncontextmenu={(e) => {
    e.preventDefault();
    menuAt = { x: e.clientX, y: e.clientY };
  }}
  ondragstart={(e) => {
    if (!drag) return;
    e.dataTransfer?.setData('text/plain', task.id);
    drag.onStart();
  }}
  ondragend={() => {
    dropping = false;
    drag?.onEnd();
  }}
  ondragover={(e) => {
    if (!drag?.over) return;
    e.preventDefault(); // ドロップを受け付ける
    dropping = true;
  }}
  ondragleave={() => (dropping = false)}
  ondrop={(e) => {
    e.preventDefault();
    dropping = false;
    drag?.onDrop();
  }}
  class="group/task relative mb-1 ml-5 rounded-lg border select-none transition-colors {dropping
    ? 'border-accent/70 bg-raised/70'
    : active
      ? 'border-line bg-raised text-fg'
      : 'border-transparent bg-raised/35 text-fg/80 hover:bg-raised/70 hover:text-fg'}"
>
  <button class="flex w-full flex-col gap-1 px-2.5 py-2 pr-7 text-left" title="{task.title}（{task.slug}）" onclick={() => void select()}>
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
        {#if status === 'waiting'}<span class="ml-auto rounded-full bg-warn/15 px-1.5 font-sans font-semibold text-warn">承認待ち</span>{/if}
      </span>
    {/if}
  </button>
  <button
    class="absolute top-1.5 right-1.5 grid size-5 place-items-center rounded text-muted opacity-0 group-hover/task:opacity-100 hover:bg-raised hover:text-fg focus-visible:opacity-100"
    aria-label={done ? `${task.title} を元に戻す` : `${task.title} を対応済みにする`}
    title={done ? '元に戻す' : '対応済みにする'}
    onclick={() => void toggleDone()}
  >
    <Icon name={done ? 'undo' : 'check'} size={14} />
  </button>
</div>
{#if menuAt}<ContextMenu items={menu} at={menuAt} onClose={() => (menuAt = null)} />{/if}
{#if confirming}<MarkDoneDialog {task} status={confirming.status} preselect={confirming.preselect} onClose={() => (confirming = null)} />{/if}
