<script lang="ts" module>
  /** ドラッグでの並び替え。対応済みのタスク（開いているときと検索中に薄く出す行）では渡さない（並び替えない） */
  export interface TaskDrag {
    /** ほかのカードを持ち上げていて、ここに落とせる */
    over: boolean;
    onStart: () => void;
    onEnd: () => void;
    onDrop: () => void;
  }
</script>

<script lang="ts">
  import { configMenu } from '../../app/config-menu';
  import { useApp } from '../../app/context';
  import { whenContext } from '../../app/when-context';
  import ContextMenu from '../../components/ContextMenu.svelte';
  import type { MenuItem } from '../../components/Menu.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import { PR_STATE_LABEL } from '../../domain/pr';
  import type { Task } from '../../domain/task';
  import StatusDot from './StatusDot.svelte';

  /**
   * タスクのカード。1 件ずつ角丸の背景を付ける。
   * 1 行目: 状態の点とタスク名（1 行。収まらないときは設定 appearance.task_title_overflow に従って省略かスライド）。
   * 2 行目: 小さい文字で、設定 appearance.task_card_meta の項目を並べる（既定は Issue・紐付いたブランチ・承認待ちの印）。
   * 右上のチェックはマウスを乗せたときだけ出し、押すと対応済みにする（対応済みなら元に戻す）。
   * 右クリックのメニューの中身は設定 layout.menus.task_context（既定は「新しいウィンドウで開く」と対応済み・元に戻す）。別ウィンドウで開いているタスクを押すと、そのウィンドウを前に出す。
   */
  let { task, drag }: { task: Task; drag?: TaskDrag } = $props();
  const app = useApp();
  const { tasks, sessions, config, windows, commands, prs, agents } = app;

  const session = $derived(sessions.get(task.id));
  const active = $derived(tasks.activeId === task.id);
  const done = $derived(tasks.isDone(task.id));
  // チャットの会話が無ければ、ターミナルで動くエージェントの TUI の状態（P9）
  const status = $derived(session?.status ?? agents.status(task.id) ?? 'idle');

  const issues = $derived(task.issues ?? []);
  const branches = $derived(issues.flatMap((i) => i.branches ?? []));
  const pr = $derived(prs.get(task.id, task.pr ?? null));
  // 2 行目に出す項目と並び（設定 appearance.task_card_meta）。中身の無い項目は出さない
  const meta = $derived(
    (config.snapshot?.config.appearance.task_card_meta ?? ['issue', 'branch', 'pr', 'approval']).filter((m) =>
      m === 'issue' ? issues.length > 0 : m === 'branch' ? branches.length > 0 : m === 'pr' ? !!pr : status === 'waiting',
    ),
  );

  // スライド: マウスを乗せている間、はみ出した分だけ左へ動かす（一定の速さに見えるよう長さで時間を変える）
  const slide = $derived(config.snapshot?.config.appearance.task_title_overflow === 'slide');
  let titleBox = $state<HTMLElement>();
  let shift = $state(0);
  const slideIn = () => {
    if (slide && titleBox) shift = Math.max(0, titleBox.scrollWidth - titleBox.clientWidth);
  };

  let dropping = $state(false);
  const toggleDone = () => commands.run(done ? 'task.reopen' : 'task.confirmDone', { task: task.id });

  // 右クリックで開くたびに、設定 layout.menus.task_context から作る（when の文脈はこのカードのタスク）
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  const openMenu = (e: MouseEvent) => {
    const entries = config.snapshot?.config.layout.menus.task_context ?? [];
    menu = { x: e.clientX, y: e.clientY, items: configMenu(commands, entries, whenContext(app, task.id), { task: task.id }) };
  };
</script>

<!-- svelte-ignore a11y_no_static_element_interactions （スライドとドラッグのためのマウス操作。キーボードでは ⌘1〜⌘9 とボタンで操作できる） -->
<div
  draggable={drag ? 'true' : undefined}
  onmouseenter={slideIn}
  onmouseleave={() => (shift = 0)}
  oncontextmenu={(e) => {
    e.preventDefault();
    openMenu(e);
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
  <button class="flex w-full flex-col gap-1 px-2.5 py-2 pr-7 text-left" title="{task.title}（{task.slug}）" onclick={() => commands.run('task.focus', { task: task.id })}>
    <span class="flex items-start gap-2">
      <!-- 点を 1 行目の文字の高さの真ん中にそろえる -->
      <span class="mt-[3px]"><StatusDot {status} /></span>
      <span bind:this={titleBox} class="min-w-0 flex-1 overflow-hidden text-[13px] leading-snug whitespace-nowrap">
        <span
          class="{slide ? 'inline-block' : 'block truncate'} transition-transform ease-linear {done ? 'line-through decoration-muted/60' : ''}"
          style="transform: translateX(-{shift}px); transition-duration: {shift ? shift * 25 : 150}ms">{task.title}</span
        >
      </span>
      {#if windows.isDetached(task.id)}
        <span class="mt-[2px] text-muted" title="別ウィンドウで開いています" aria-label="別ウィンドウで開いています"><Icon name="new-window" size={12} /></span>
      {/if}
    </span>
    {#if meta.length}
      <span class="flex items-center gap-2 pl-[22px] font-mono text-[10px] leading-4 text-muted">
        {#each meta as m (m)}
          {#if m === 'issue'}
            <span class="flex items-center gap-0.5" title={issues.map((i) => `#${i.number} ${i.title}`).join('\n')}>
              <Icon name="issue" size={12} />{#if issues.length > 1}<span class="tabular-nums">+{issues.length - 1}</span>{/if}
            </span>
          {:else if m === 'branch'}
            <span class="flex items-center gap-0.5" title={branches.join('\n')}>
              <Icon name="git" size={12} />{#if branches.length > 1}<span class="tabular-nums">+{branches.length - 1}</span>{/if}
            </span>
          {:else if m === 'pr' && pr}
            <span class="flex items-center gap-0.5 {pr.state === 'merged' ? 'text-info' : pr.state === 'closed' ? 'text-err' : 'text-ok'}" title="PR #{pr.number}（{PR_STATE_LABEL[pr.state]}）">
              <Icon name="git" size={12} />#{pr.number}
            </span>
          {:else}
            <!-- 最後に置いたときは右端に寄せる（既定の見た目） --><span class="rounded-full bg-warn/15 px-1.5 font-sans font-semibold text-warn {m === meta.at(-1) ? 'ml-auto' : ''}">承認待ち</span>
          {/if}
        {/each}
      </span>
    {/if}
  </button>
  <button
    class="absolute top-1.5 right-1.5 grid size-5 place-items-center rounded text-muted opacity-0 group-hover/task:opacity-100 hover:bg-raised hover:text-fg focus-visible:opacity-100"
    aria-label={done ? `${task.title} を未対応に戻す` : `${task.title} を対応済みにする`}
    title={done ? '未対応に戻す' : '対応済みにする'}
    onclick={toggleDone}
  >
    <Icon name={done ? 'undo' : 'check'} size={14} />
  </button>
</div>
{#if menu}<ContextMenu items={menu.items} at={menu} onClose={() => (menu = null)} />{/if}
