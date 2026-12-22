<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import type { ChangedFile } from '../../domain/diff';
  import type { PanelParams } from '../../domain/panel';
  import FileContentView from './FileContentView.svelte';
  import FileDiffView from './FileDiffView.svelte';

  let { taskId }: PanelParams = $props();
  const { ports, tasks, config, ui, sessions, commands, reviewNotes } = useApp();
  const noteCount = $derived(reviewNotes.list(taskId).length);

  let files = $state<ChangedFile[] | null>(null);
  let error = $state<string | null>(null);
  /** 読み直すたびに増やす（各ファイルの中身も読み直させる） */
  let round = $state(0);
  let box: HTMLDivElement;
  /** file.open で頼まれたが、差分のないファイル（中身を読むだけで出す） */
  let missing = $state<{ path: string; line?: number } | null>(null);
  /** 関連付け直した回数（CLI の worktree.attach でも）。変わったら一覧も各ファイルの差分も読み直す（同じパスでも前の場所の差分を残さない） */
  const epoch = $derived(tasks.worktreeEpochs[taskId] ?? 0);
  let listed = untrack(() => epoch);
  $effect(() => {
    const task = tasks.byId(taskId);
    void round;
    if (!task) return;
    error = null;
    // 前の場所の一覧で各ファイルを読まない（未追跡かどうかが場所で違うと、新しい場所の中身を誤った種類で読む）
    if (epoch !== listed) {
      files = null;
      listed = epoch;
    }
    let stale = false;
    ports.diff.files(task).then(
      (f) => !stale && (files = f),
      (e) => !stale && (error = e instanceof Error ? e.message : String(e)),
    );
    return () => void (stale = true);
  });
  const opts = $derived(config.snapshot?.config.diff);

  // ソース管理でコミット・push したら読み直す（「未追加」などの印を今の状態に合わせる）
  $effect(() => {
    if (ui.scmChanged) untrack(() => round++);
  });

  // エージェントのターンが終わったら読み直す（会話の後に Diff を開いたままでも、書き換えた分が出るように）
  const finished = $derived(sessions.get(taskId)?.finished ?? null);
  let lastFinished = untrack(() => finished);
  $effect(() => {
    const f = finished;
    if (f === 'done' && lastFinished !== 'done') untrack(() => round++);
    lastFinished = f;
  });

  function load(file: ChangedFile) {
    const task = tasks.byId(taskId);
    if (!task) return Promise.reject(new Error(`タスク ${taskId} がありません`));
    return ports.diff.file(task, file, { context: opts?.context_lines ?? 3, ignoreWhitespace: opts?.ignore_whitespace ?? false });
  }

  // file.open（既定の開く先が Diff タブ）: そのファイルの差分の位置へ動かす。
  // 頼んだタスクの Diff タブだけが、頼まれたときに 1 回だけ動く（差分を読み直すたびに戻さない）
  let revealed = 0;
  $effect(() => {
    const reveal = ui.revealFile;
    if (!reveal || !files || reveal.task !== taskId || reveal.seq === revealed) return;
    revealed = reveal.seq;
    // missing を読むと、書くたびにこの effect が回り直すので、手元の値で決める
    const next = files.some((d) => d.path === reveal.path) ? null : { path: reveal.path, line: reveal.line };
    missing = next;
    if (next) box?.scrollTo({ top: 0 });
    else void tick().then(() => box?.querySelector(`[data-diff-path="${CSS.escape(reveal.path)}"]`)?.scrollIntoView({ block: 'start' }));
  });
</script>

<div bind:this={box} class="h-full overflow-auto bg-panel p-3">
  {#if missing}
    <!-- 差分の一覧を読み直しても、同じファイルと行なら読み直さない -->
    {#key `${missing.path}:${missing.line}`}<FileContentView path={missing.path} line={missing.line} {load} />{/key}
  {/if}
  {#if error}
    <div class="text-err">差分を読み込めません: {error}</div>
  {:else if files === null}
    <div class="text-muted">読み込み中…</div>
  {:else}
    <div class="mb-2 flex items-center gap-2 text-xs text-muted">
      <span class="flex-1">ベースとの差分 · {files.length} ファイル</span>
      <button class="rounded px-1.5 hover:bg-raised" onclick={() => round++}>更新</button>
    </div>
    <!-- 行に書いたメモ（行番号の右の「+」で書く）。まとめてこのタスクのエージェントに送る -->
    {#if noteCount}
      <div class="sticky top-0 z-10 mb-2 flex items-center gap-2 rounded-md border border-warn/40 bg-raised px-2.5 py-1.5 text-xs">
        <span class="flex-1">メモ {noteCount} 件</span>
        <!-- 送り先はボタンの下に出すメニューで選ぶ -->
        <button
          class="rounded bg-accent px-2 py-0.5 font-semibold text-bg"
          aria-haspopup="menu"
          onclick={(e) => {
            const r = e.currentTarget.getBoundingClientRect();
            commands.run('review.sendNotes', { task: taskId, at: { x: r.left, y: r.bottom + 4 } });
          }}>エージェントに送信…</button
        >
        <button class="rounded border border-line px-2 py-0.5" onclick={() => void reviewNotes.remove(taskId, reviewNotes.list(taskId))}>すべて削除</button>
      </div>
    {/if}
    {#if files.length === 0}
      <div class="text-muted">ベースとの差分はありません</div>
    {/if}
    {#each files as f (`${epoch}:${f.path}`)}
      <FileDiffView {taskId} file={f} load={() => load(f)} {round} split={opts?.style === 'split'} wrap={opts?.wrap ?? false} external={opts?.external_tool ?? null} />
    {/each}
  {/if}
</div>
