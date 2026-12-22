<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import { AGENT_LABEL, ago, type AgentSessionSummary } from '../../domain/agent-history';

  /**
   * 右パネルの「セッション」: このタスクの作業フォルダで、ターミナルで動かしたエージェントの過去のセッション（新しい順）。
   * 名前と中身で検索できる。押すと新しいターミナルのタブで続きから再開し、⑂ で分岐して別のセッションとして始める。
   * 今ターミナルで動いているものは「実行中」を出し、押すとそのタブに移る。
   */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks, commands } = useApp();

  let query = $state('');
  let list = $state<AgentSessionSummary[] | null>(null);
  let error = $state<string | null>(null);
  /** 今ターミナルで動いているセッション ID → そのパネル */
  let running = $state<Map<string, string>>(new Map());
  let round = $state(0);

  $effect(() => {
    const task = tasks.byId(taskId);
    const q = query;
    void round;
    if (!task) return;
    let stale = false;
    // 打っている途中では読み直さない
    const timer = setTimeout(async () => {
      try {
        const cwd = (await ports.taskInfo.info(task)).location;
        const [found, terminals] = await Promise.all([
          ports.core.run('agentHistory.list', { cwd, query: q }) as Promise<AgentSessionSummary[]>,
          ports.core.run('terminal.list', {}) as Promise<{ task: string; panel: string; agentSession?: { id?: string } }[]>,
        ]);
        if (stale) return;
        list = found;
        running = new Map(terminals.filter((t) => t.task === taskId && t.agentSession?.id).map((t) => [t.agentSession!.id!, t.panel]));
        error = null;
      } catch (e) {
        if (!stale) error = e instanceof Error ? e.message : String(e);
      }
    }, q ? 200 : 0);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  const open = (s: AgentSessionSummary, fork: boolean) => {
    const panel = !fork && running.get(s.id);
    if (panel) commands.run('tab.focus', { panel });
    else commands.run('agentSession.resume', { agent: s.agent, id: s.id, fork });
  };
</script>

<div class="flex h-full flex-col text-xs">
  <div class="flex items-center gap-1 border-b border-line p-2">
    <input
      type="search"
      bind:value={query}
      class="min-w-0 flex-1 rounded-md border border-line bg-panel px-2 py-1 outline-none focus:border-accent"
      placeholder="名前・内容で検索"
      aria-label="セッションを検索"
    />
    <button class="rounded p-1 text-muted hover:bg-raised hover:text-fg" aria-label="更新" title="更新" onclick={() => round++}>
      <Icon name="history" size={14} />
    </button>
  </div>
  <div class="min-h-0 flex-1 overflow-y-auto">
    {#if error}
      <div class="px-3 py-2 text-err">{error}</div>
    {:else if list === null}
      <div class="px-3 py-2 text-muted">読み込み中…</div>
    {:else}
      {#each list as s (s.agent + s.id)}
        {@const a = AGENT_LABEL[s.agent]}
        <div class="group flex items-center gap-2 border-b border-line/60 px-2 py-1.5 hover:bg-raised/60">
          <button class="flex min-w-0 flex-1 items-center gap-2 text-left" title="{s.title}（続きから再開）" onclick={() => open(s, false)}>
            <span class="shrink-0">{#if a}<ProviderLogo provider={a.provider} size={14} />{:else}<Icon name="terminal" size={14} />{/if}</span>
            <span class="min-w-0 flex-1">
              <span class="block truncate">{s.title || '（名前なし）'}</span>
              <span class="block text-[10px] text-muted">
                {ago(s.updated)} · 発言 {s.messages}{#if running.has(s.id)} · <span class="text-ok">実行中</span>{/if}
              </span>
            </span>
          </button>
          <button
            class="shrink-0 rounded px-1.5 py-0.5 text-muted opacity-0 group-hover:opacity-100 hover:bg-panel hover:text-fg focus-visible:opacity-100"
            title="分岐して別のセッションとして開始"
            aria-label="{s.title} から分岐して開始"
            onclick={() => open(s, true)}
          >
            分岐
          </button>
        </div>
      {:else}
        <div class="px-3 py-2 text-muted">{query.trim() ? '一致するセッションはありません' : 'このタスクで実行したエージェントのセッションはまだありません'}</div>
      {/each}
    {/if}
  </div>
</div>
