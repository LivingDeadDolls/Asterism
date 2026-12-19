<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { useApp } from '../../app/context';
  import { countChanges, type ChangedFile, type DiffLine, type FileDiff } from '../../domain/diff';
  import { externalDiffCommand } from '../../domain/external-diff';
  import { anchorOf, numberLines, type NumberedLine, type ReviewNote } from '../../domain/review-notes';
  import { highlightDiff } from './highlight';

  // 自前の描画。色は highlight.js（必要な言語だけ。highlight.ts）
  /** 中身（`load`）は、このファイルが画面に入ったときに初めて読む（表示しているファイルの分だけ計算する。DESIGN §7）。external は設定 `diff.external_tool`（あれば、ターミナルのタブで開くボタンを出す） */
  let {
    taskId,
    file,
    load,
    split,
    wrap,
    external,
    round,
  }: {
    taskId: string;
    file: ChangedFile;
    load: () => Promise<FileDiff>;
    split: boolean;
    wrap: boolean;
    external: string | null;
    /** 差分の読み直しの回（変わったら、もう読んだ中身を読み直す。部品は作り直さず、書いている途中のメモを残す） */
    round: number;
  } = $props();

  let diff = $state<FileDiff | null>(null);
  let error = $state<string | null>(null);
  let el: HTMLElement;
  const c = $derived(diff ? countChanges(diff) : null);
  const { commands, ui, reviewNotes } = useApp();

  // 差分の行のメモ（レビューのコメント）。行の「+」で書き、まとめてエージェントに送る（DiffPanel）
  const notes = $derived(reviewNotes.list(taskId).filter((n) => n.path === file.path));
  const notesAt = (side: 'new' | 'old', line: number) => notes.filter((n) => n.side === side && n.line === line);
  let editing = $state<{ side: 'new' | 'old'; line: number; excerpt: string; id: string | null; text: string } | null>(null);
  function startNote(l: NumberedLine, note?: ReviewNote) {
    const at = anchorOf(l);
    if (at) editing = { ...at, excerpt: l.text, id: note?.id ?? null, text: note?.text ?? '' };
  }
  async function saveNote() {
    const e = editing;
    if (!e || !e.text.trim()) return;
    const all = reviewNotes.list(taskId);
    const note: ReviewNote = { id: e.id ?? crypto.randomUUID(), path: file.path, side: e.side, line: e.line, excerpt: e.excerpt, text: e.text.trim() };
    editing = null;
    await reviewNotes.set(taskId, e.id ? all.map((n) => (n.id === e.id ? note : n)) : [...all, note]);
  }
  const removeNote = (id: string) => reviewNotes.set(taskId, reviewNotes.list(taskId).filter((n) => n.id !== id));
  // 外部の diff ツールは、そのタスクのターミナル（作業フォルダはワークツリー）で動かす
  const openExternal = (tool: string) => (ui.pendingTerminal = { taskId, command: externalDiffCommand(tool, file, diff?.from ?? null) });
  const tone = (t: DiffLine['type']) => (t === 'add' ? 'bg-ok/10 text-ok' : t === 'del' ? 'bg-err/10 text-err' : '');
  const sign = (t: DiffLine['type']) => (t === 'add' ? '+' : t === 'del' ? '-' : ' ');
  const KIND_LABEL: Record<ChangedFile['kind'], string> = { M: '変更', A: '追加', D: '削除', R: '名前の変更', '?': '未追跡' };

  /** 行ごとの色付きの HTML（hunk ごと）。色を付けないファイル・読み込み中は null（色なしで出す） */
  let colors = $state<string[][] | null>(null);
  /** 読み直すたびに増やす（前の回の色付けが後から届いても入れない） */
  let fetched = 0;
  let started = false;
  const fetchDiff = () =>
    load().then(
      (d) => {
        const seq = ++fetched;
        diff = d;
        error = null;
        colors = null;
        void highlightDiff(d, file.path).then((c) => seq === fetched && (colors = c));
      },
      (e) => (error = e instanceof Error ? e.message : String(e)),
    );
  let lastRound = untrack(() => round);
  $effect(() => {
    const r = round;
    if (r === lastRound) return;
    lastRound = r;
    if (started) void fetchDiff();
  });

  onMount(() => {
    const seen = new IntersectionObserver((entries) => {
      if (!entries.some((e) => e.isIntersecting)) return;
      seen.disconnect();
      started = true;
      void fetchDiff();
    });
    seen.observe(el);
    return () => seen.disconnect();
  });
</script>

<!-- 1 行: 行番号・メモを書く「+」・中身。その行のメモと、書いている途中の欄を下に出す -->
{#snippet row(l: NumberedLine & { html?: string }, side: 'new' | 'old')}
  {@const at = anchorOf(l)}
  {@const no = side === 'old' ? l.oldNo : l.newNo}
  <div class="group/line flex {tone(l.type)}">
    <span class="w-10 shrink-0 pr-1 text-right text-muted/60 select-none">{no ?? ''}</span>
    <button
      class="w-4 shrink-0 text-center text-accent opacity-0 group-hover/line:opacity-100 focus-visible:opacity-100 disabled:hidden"
      aria-label="{file.path}:{at?.line} にメモを追加"
      title="この行にメモを追加"
      disabled={!at}
      onclick={() => startNote(l)}
    >+</button>
    <div class="min-w-0 flex-1 pr-3 {wrap ? 'whitespace-pre-wrap' : 'whitespace-pre'}">{#if l.html === undefined}{sign(l.type)} {l.text}{:else}{sign(l.type)} <span class="text-fg">{@html l.html}</span>{/if}</div>
  </div>
  <!-- split 表示では、変わっていない行が左右に出る。メモと書く欄は、その行の置き場所（at.side）の列にだけ出す -->
  {#if at && at.side === side}
    {#each notesAt(at.side, at.line) as n (n.id)}
      <div class="mx-3 my-1 flex items-start gap-2 rounded border border-warn/40 bg-warn/10 px-2 py-1 font-sans text-fg">
        <span class="min-w-0 flex-1 whitespace-pre-wrap">{n.text}</span>
        <button class="text-muted hover:text-fg" onclick={() => startNote(l, n)}>編集</button>
        <button class="text-muted hover:text-err" onclick={() => removeNote(n.id)}>削除</button>
      </div>
    {/each}
    {#if editing && editing.side === at.side && editing.line === at.line}
      <div class="mx-3 my-1 flex flex-col gap-1 rounded border border-accent/60 bg-panel p-2 font-sans">
        <!-- svelte-ignore a11y_autofocus -->
        <textarea
          bind:value={editing.text}
          rows="2"
          autofocus
          class="w-full resize-y rounded border border-line bg-bg px-2 py-1 outline-none focus:border-accent"
          placeholder="この行へのメモ（⌘Enter で保存、Esc でキャンセル）"
          aria-label="この行へのメモ"
          onkeydown={(e) => {
            if (e.key === 'Enter' && e.metaKey && !e.isComposing) void saveNote();
            else if (e.key === 'Escape') editing = null;
          }}
        ></textarea>
        <div class="flex justify-end gap-1.5">
          <button class="rounded border border-line px-2 py-0.5" onclick={() => (editing = null)}>キャンセル</button>
          <button class="rounded bg-accent px-2 py-0.5 text-bg disabled:opacity-40" disabled={!editing.text.trim()} onclick={() => void saveNote()}>保存</button>
        </div>
      </div>
    {/if}
  {/if}
{/snippet}

<section bind:this={el} class="mb-3 scroll-mt-3 overflow-hidden rounded-md border border-line font-mono text-xs" data-diff-path={file.path}>
  <header class="flex gap-2 border-b border-line bg-raised px-3 py-1.5">
    <button class="flex-1 truncate text-left hover:underline" title="{file.path} を開く" onclick={() => commands.run('file.open', { path: file.path })}>
      {#if file.oldPath}<span class="text-muted">{file.oldPath} → </span>{/if}{file.path}
    </button>
    <span class="text-muted">{KIND_LABEL[file.kind]}</span>
    {#if external && diff}<button class="text-muted hover:underline" title="diff.external_tool のツールをターミナルで開く" onclick={() => openExternal(external)}>外部ツール</button>{/if}
    {#if c}<span class="text-ok">+{c.add}</span><span class="text-err">−{c.del}</span>{/if}
  </header>
  {#if error}
    <div class="px-3 py-1 text-err">{error}</div>
  {:else if !diff}
    <div class="px-3 py-1 text-muted">読み込み中…</div>
  {:else if diff.binary}
    <div class="px-3 py-1 text-muted">バイナリファイル（行の差分はありません）</div>
  {/if}
  {#each diff?.hunks ?? [] as h, hi (hi)}
    <!-- 色付きの HTML は highlight.js が文字をエスケープしたもの -->
    {@const lines = numberLines(h).map((l, i) => ({ ...l, html: colors?.[hi]?.[i] }))}
    <div class="bg-info/10 px-3 py-0.5 text-info">{h.header}</div>
    {#if split}
      <div class="grid grid-cols-2">
        <div class="min-w-0 border-r border-line">
          {#each lines.filter((l) => l.type !== 'add') as l, i (i)}{@render row(l, 'old')}{/each}
        </div>
        <div class="min-w-0">
          {#each lines.filter((l) => l.type !== 'del') as l, i (i)}{@render row(l, 'new')}{/each}
        </div>
      </div>
    {:else}
      {#each lines as l, i (i)}{@render row(l, l.type === 'del' ? 'old' : 'new')}{/each}
    {/if}
  {/each}
</section>
