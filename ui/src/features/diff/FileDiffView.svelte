<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import { countChanges, type ChangedFile, type DiffLine, type FileDiff } from '../../domain/diff';
  import { externalDiffCommand } from '../../domain/external-diff';

  // shortcut: 自前の簡易描画。シンタックスハイライトが要るときに @pierre/diffs へ差し替える
  /** 中身（`load`）は、このファイルが画面に入ったときに初めて読む（表示しているファイルの分だけ計算する。DESIGN §7）。external は設定 `diff.external_tool`（あれば、ターミナルのタブで開くボタンを出す） */
  let {
    taskId,
    file,
    load,
    split,
    wrap,
    external,
  }: { taskId: string; file: ChangedFile; load: () => Promise<FileDiff>; split: boolean; wrap: boolean; external: string | null } = $props();

  let diff = $state<FileDiff | null>(null);
  let error = $state<string | null>(null);
  let el: HTMLElement;
  const c = $derived(diff ? countChanges(diff) : null);
  const { commands, ui } = useApp();
  // 外部の diff ツールは、そのタスクのターミナル（作業フォルダはワークツリー）で動かす
  const openExternal = (tool: string) => (ui.pendingTerminal = { taskId, command: externalDiffCommand(tool, file, diff?.from ?? null) });
  const tone = (t: DiffLine['type']) => (t === 'add' ? 'bg-ok/10 text-ok' : t === 'del' ? 'bg-err/10 text-err' : '');
  const sign = (t: DiffLine['type']) => (t === 'add' ? '+' : t === 'del' ? '-' : ' ');
  const KIND_LABEL: Record<ChangedFile['kind'], string> = { M: '変更', A: '追加', D: '削除', R: '名前の変更', '?': '未追加' };

  onMount(() => {
    const seen = new IntersectionObserver((entries) => {
      if (!entries.some((e) => e.isIntersecting)) return;
      seen.disconnect();
      load().then(
        (d) => (diff = d),
        (e) => (error = e instanceof Error ? e.message : String(e)),
      );
    });
    seen.observe(el);
    return () => seen.disconnect();
  });
</script>

<section bind:this={el} class="mb-3 scroll-mt-3 overflow-hidden rounded-md border border-line font-mono text-xs" data-diff-path={file.path}>
  <header class="flex gap-2 border-b border-line bg-raised px-3 py-1.5">
    <button class="flex-1 truncate text-left hover:underline" title="{file.path} を開く" onclick={() => commands.run('file.open', { path: file.path })}>
      {#if file.oldPath}<span class="text-muted">{file.oldPath} → </span>{/if}{file.path}
    </button>
    <span class="text-muted">{KIND_LABEL[file.kind]}</span>
    {#if external && diff}<button class="text-muted hover:underline" title="設定 diff.external_tool をターミナルで開く" onclick={() => openExternal(external)}>外部ツール</button>{/if}
    {#if c}<span class="text-ok">+{c.add}</span><span class="text-err">−{c.del}</span>{/if}
  </header>
  {#if error}
    <div class="px-3 py-1 text-err">{error}</div>
  {:else if !diff}
    <div class="px-3 py-1 text-muted">読み込み中…</div>
  {:else if diff.binary}
    <div class="px-3 py-1 text-muted">バイナリのファイル（行の差分はありません）</div>
  {/if}
  {#each diff?.hunks ?? [] as h, hi (hi)}
    <div class="bg-info/10 px-3 py-0.5 text-info">{h.header}</div>
    {#if split}
      <div class="grid grid-cols-2">
        <div class="border-r border-line">
          {#each h.lines.filter((l) => l.type !== 'add') as l, i (i)}
            <div class="px-3 {tone(l.type)} {wrap ? 'whitespace-pre-wrap' : 'whitespace-pre'}">{sign(l.type)} {l.text}</div>
          {/each}
        </div>
        <div>
          {#each h.lines.filter((l) => l.type !== 'del') as l, i (i)}
            <div class="px-3 {tone(l.type)} {wrap ? 'whitespace-pre-wrap' : 'whitespace-pre'}">{sign(l.type)} {l.text}</div>
          {/each}
        </div>
      </div>
    {:else}
      {#each h.lines as l, i (i)}
        <div class="px-3 {tone(l.type)} {wrap ? 'whitespace-pre-wrap' : 'whitespace-pre'}">{sign(l.type)} {l.text}</div>
      {/each}
    {/if}
  {/each}
</section>
