<script lang="ts">
  import { untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import { focusAgentTab } from '../../app/focus-agent';
  import Icon from '../../components/icons/Icon.svelte';
  import { AGENT_LABEL } from '../../domain/agent-history';
  import { elapsed, type RunningAgent } from '../../domain/terminal-agent';

  /**
   * エージェントの一覧（サイドバーの上、受信箱の隣）: すべてのタスクのターミナルで動いているエージェントを、
   * タスク名・エージェント・状態・経過時間で並べる。押すとそのタスクのそのタブへ移る。コマンド agents.open でも開く。
   */
  /** 一覧を出す位置（窓の左端から。サイドバーを閉じたときの縦の列からは、列の右に出す） */
  let { at = 'left-2' }: { at?: string } = $props();
  const app = useApp();
  const { agents, tasks, ui } = app;

  const STATE: Record<RunningAgent['state']['state'], { label: string; tone: string }> = {
    waiting: { label: '承認待ち', tone: 'bg-warn' },
    working: { label: '作業中', tone: 'bg-info' },
    idle: { label: '入力待ち', tone: 'bg-ok' },
  };
  const waiting = $derived(agents.running.filter((a) => a.state.state === 'waiting').length);
  const agentName = (a: RunningAgent) => (a.agent ? (AGENT_LABEL[a.agent]?.label ?? a.agent) : 'エージェント');

  let now = $state(Date.now());
  // 件数は $derived で受ける（読み直しが一覧の値を置き換えるたびに、下の effect がまた読み直して回らないように）
  const count = $derived(agents.running.length);
  // 開いている間だけ、経過時間を数え直し、増えたエージェントの名前を core から読み直す
  $effect(() => {
    if (!ui.agentsOpen) return;
    void count;
    untrack(() => void agents.refresh());
  });
  $effect(() => {
    if (!ui.agentsOpen) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 1000);
    const close = (e: Event) => {
      if (e instanceof KeyboardEvent ? e.key === 'Escape' : !(e.target as HTMLElement).closest('[data-agents]')) ui.agentsOpen = false;
    };
    // 開いた押下そのものの後に付ける
    const later = setTimeout(() => {
      window.addEventListener('click', close);
      window.addEventListener('keydown', close);
    });
    return () => {
      clearInterval(timer);
      clearTimeout(later);
      window.removeEventListener('click', close);
      window.removeEventListener('keydown', close);
    };
  });

  function open(a: RunningAgent) {
    ui.agentsOpen = false;
    void focusAgentTab(app, a.task, a.panel);
  }
</script>

<div class="relative" data-agents>
  <button
    class="relative rounded p-1 text-muted hover:bg-raised hover:text-fg"
    aria-label={waiting ? `エージェントの一覧（承認待ち ${waiting} 件）` : 'エージェントの一覧'}
    title="エージェントの一覧"
    aria-expanded={ui.agentsOpen}
    onclick={() => (ui.agentsOpen = !ui.agentsOpen)}
  >
    <Icon name="bot" />
    {#if waiting}
      <span class="absolute -top-0.5 -right-0.5 grid h-3.5 min-w-3.5 place-items-center rounded-full bg-warn px-0.5 text-[9px] leading-none font-semibold text-bg">{waiting}</span>
    {/if}
  </button>
  {#if ui.agentsOpen}
    <!-- サイドバーの幅より広いので、窓の左端から出す（受信箱と同じ） -->
    <div class="fixed top-[38px] {at} z-50 flex max-h-[60vh] w-96 flex-col rounded-md border border-line bg-panel text-xs shadow-xl" role="dialog" aria-label="エージェントの一覧">
      <div class="border-b border-line px-3 py-2 font-semibold">エージェントの一覧</div>
      <div class="min-h-0 overflow-y-auto">
        {#each agents.running as a (a.terminal)}
          <button class="flex w-full items-center gap-2 border-b border-line/60 px-3 py-2 text-left hover:bg-raised/60" onclick={() => open(a)}>
            <span class="size-2 shrink-0 rounded-full {STATE[a.state.state].tone}" aria-hidden="true"></span>
            <span class="min-w-0 flex-1">
              <span class="block truncate font-semibold">{tasks.byId(a.task)?.title ?? a.task}</span>
              <span class="block truncate text-muted">
                {agentName(a)}・{STATE[a.state.state].label}{a.state.state === 'waiting' && a.state.message ? `: ${a.state.message}` : ''}
              </span>
            </span>
            <span class="shrink-0 text-[10px] text-muted tabular-nums">{elapsed(a.since, now)}</span>
          </button>
        {:else}
          <div class="px-3 py-3 text-muted">ターミナルで実行中のエージェントはありません</div>
        {/each}
      </div>
    </div>
  {/if}
</div>
