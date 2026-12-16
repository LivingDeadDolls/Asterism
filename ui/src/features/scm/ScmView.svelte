<script lang="ts">
  import { untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import { defaultPrBody, PR_STATE_LABEL, type NewPullRequest } from '../../domain/pr';
  import PrDialog from './PrDialog.svelte';
  import type { ChangeKind, ScmStatus } from '../../domain/scm';

  let { taskId }: { taskId: string } = $props();
  const { ports, tasks, prs, sessions, ui } = useApp();

  // エージェントのターンが終わったら読み直す（書き換えた分が変更に出るように）
  const finished = $derived(sessions.get(taskId)?.finished ?? null);
  let lastFinished = untrack(() => finished);
  $effect(() => {
    const f = finished;
    if (f === 'done' && lastFinished !== 'done') untrack(() => round++);
    lastFinished = f;
  });

  let status = $state<ScmStatus | null>(null);
  /** 読み直すたびに増やす */
  let round = $state(0);
  let message = $state('');
  let busy = $state<'commit' | 'push' | null>(null);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);
  /** PR を GitHub から読めなかった理由（gh が無い・GitHub のリモートが無いなど） */
  let prError = $state<string | null>(null);
  const pr = $derived(prs.get(taskId, tasks.byId(taskId)?.pr ?? null));
  $effect(() => {
    const task = tasks.byId(taskId);
    void round;
    if (!task) return;
    ports.scm.status(task).then(
      (s) => (status = s),
      (e) => (error = e instanceof Error ? e.message : String(e)),
    );
    // PR は GitHub に聞く（カードにも出すので、覚えておく）
    prError = null;
    ports.scm.pr(task).then(
      (p) => prs.set(taskId, p),
      (e) => (prError = e instanceof Error ? e.message : String(e)),
    );
  });

  const tone: Record<ChangeKind, string> = { M: 'text-warn', A: 'text-ok', D: 'text-err', R: 'text-info', '?': 'text-muted' };
  const staged = $derived(status?.changes.filter((c) => c.staged) ?? []);
  const unstaged = $derived(status?.changes.filter((c) => !c.staged) ?? []);
  const canCommit = $derived(!busy && !!message.trim() && (status?.changes.length ?? 0) > 0);

  /** コミット・push・PR の共通部分: 二度押しを防ぎ、失敗は理由をそのまま出し、終わったら読み直す */
  async function act(kind: 'commit' | 'push', run: () => Promise<string>) {
    busy = kind;
    error = notice = null;
    try {
      notice = await run();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = null;
      round++;
      ui.scmChanged++;
    }
  }

  function commit() {
    const task = tasks.byId(taskId);
    if (!task || !canCommit) return;
    void act('commit', async () => {
      const hash = await ports.scm.commit(task, message.trim());
      message = '';
      return `${hash} をコミットしました`;
    });
  }

  function push() {
    const task = tasks.byId(taskId);
    if (task) void act('push', async () => (await ports.scm.push(task), `${status?.branch ?? ''} を push しました`));
  }

  /** PR を作る前の確認（GitHub に公開されるので、タイトルと本文を見せて直せるようにする） */
  let prDraft = $state<NewPullRequest | null>(null);

  /** 確認を開く。既定はタイトルがタスク名、本文が最初の指示と紐付いた Issue。先に push しておくこと */
  function openPr() {
    const task = tasks.byId(taskId);
    if (!task) return;
    prDraft = { title: task.title, body: defaultPrBody(task.launch?.prompt ?? '', (task.issues ?? []).map((i) => i.number)), draft: false };
  }

  async function createPr(pr: NewPullRequest) {
    const task = tasks.byId(taskId);
    if (!task) throw new Error(`タスク ${taskId} がありません`);
    const made = await ports.scm.createPr(task, pr);
    prs.set(taskId, made);
    notice = `PR #${made.number} を作りました`;
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter' && e.metaKey && !e.isComposing) {
      e.preventDefault();
      commit();
    }
  }
</script>

{#snippet changes(title: string, list: ScmStatus['changes'])}
  <div class="mt-3 mb-1 px-3 text-[11px] font-semibold text-muted">{title}（{list.length}）</div>
  {#each list as c (c.path)}
    <div class="flex items-center gap-2 px-3 py-0.5">
      <span class="min-w-0 flex-1 truncate">{c.path}</span>
      <span class="font-mono {tone[c.kind]}">{c.kind}</span>
    </div>
  {:else}
    <div class="px-3 text-muted">なし</div>
  {/each}
{/snippet}

{#if status}
  <div class="text-xs">
    <div class="flex items-start gap-2 border-b border-line px-3 py-2">
      <div class="min-w-0 flex-1">
        <div class="truncate font-mono">⎇ {status.branch}</div>
        <div class="mt-0.5 text-[11px] text-muted">{status.base ? `${status.base.slice(0, 12)} より ↑${status.ahead} ↓${status.behind}` : 'ベースなし'}</div>
      </div>
      <button class="rounded px-1.5 text-muted hover:bg-raised" onclick={() => round++}>読み直す</button>
    </div>
    <div class="border-b border-line px-3 py-2">
      <textarea
        bind:value={message}
        onkeydown={onKey}
        rows="2"
        placeholder="コミットのメッセージ（⌘Enter でコミット）"
        aria-label="コミットのメッセージ"
        class="w-full resize-none rounded border border-line bg-bg px-2 py-1 outline-none focus:border-accent"
      ></textarea>
      <div class="mt-1 flex gap-1.5">
        <button class="flex-1 rounded bg-accent px-2 py-1 text-bg disabled:opacity-40" disabled={!canCommit} onclick={commit}>
          {busy === 'commit' ? 'コミット中…' : '全部コミット'}
        </button>
        <button class="rounded border border-line px-2 py-1 disabled:opacity-40" disabled={!!busy} onclick={push}>{busy === 'push' ? 'push 中…' : 'push'}</button>
      </div>
      {#if error}<div class="mt-1 whitespace-pre-wrap text-err">{error}</div>{/if}
      {#if notice}<div class="mt-1 text-ok">{notice}</div>{/if}
    </div>
    <div class="border-b border-line px-3 py-2">
      {#if pr}
        <div class="flex items-center gap-2">
          <span class="font-semibold">PR #{pr.number}</span>
          <span class="rounded-full bg-raised px-1.5 text-[10px]">{PR_STATE_LABEL[pr.state]}</span>
        </div>
        <div class="mt-0.5 truncate font-mono text-[11px] text-muted select-text" title={pr.url}>{pr.url}</div>
      {:else}
        <button class="w-full rounded border border-line px-2 py-1 disabled:opacity-40" disabled={!!busy || !!prError} onclick={openPr}>
          PR を作る…
        </button>
        {#if prError}<div class="mt-1 whitespace-pre-wrap text-[11px] text-muted">PR を読めません: {prError}</div>{/if}
      {/if}
    </div>
    {@render changes('ステージ済み', staged)}
    {@render changes('変更', unstaged)}
    <div class="mt-3 mb-1 px-3 text-[11px] font-semibold text-muted">コミット</div>
    {#each status.commits as c (c.hash)}
      <div class="flex gap-2 px-3 py-0.5"><span class="font-mono text-muted">{c.hash}</span><span class="truncate">{c.subject}</span></div>
    {:else}
      <div class="px-3 text-muted">まだありません</div>
    {/each}
  </div>
{:else if error}
  <div class="px-3 py-2 text-xs text-err">{error}</div>
{/if}

{#if prDraft && status}
  <PrDialog branch={status.branch} initial={prDraft} onCreate={createPr} onClose={() => (prDraft = null)} />
{/if}
