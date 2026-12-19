<script lang="ts">
  import { tick } from 'svelte';
  import type { ChangedFile, FileDiff } from '../../domain/diff';

  /**
   * ベースとの差分が無いファイルの中身を、読むだけで出す（file.open で開いたとき。エディタは入れない: DESIGN §2）。
   * 中身は「空のファイルとの差分」として読み、行番号を付けて出す。`line` があればその行へ動かして目立たせる。
   */
  let { path, line, load }: { path: string; line?: number; load: (file: ChangedFile) => Promise<FileDiff> } = $props();

  let lines = $state<string[] | null>(null);
  let binary = $state(false);
  let error = $state<string | null>(null);
  let box: HTMLDivElement;

  $effect(() => {
    const p = path;
    lines = null;
    error = null;
    load({ path: p, kind: '?' }).then(
      (d) => {
        binary = !!d.binary;
        lines = d.hunks.flatMap((h) => h.lines.map((l) => l.text));
      },
      (e) => (error = e instanceof Error ? e.message : String(e)),
    );
  });

  $effect(() => {
    if (!lines || !line) return;
    void tick().then(() => box?.querySelector(`[data-line="${line}"]`)?.scrollIntoView({ block: 'center' }));
  });
</script>

<div bind:this={box} class="mb-3 rounded-md border border-line">
  <div class="border-b border-line px-2 py-1 font-mono text-xs">{path}<span class="ml-2 text-muted">ベースとの差分なし · 読み取り専用</span></div>
  {#if error}
    <div class="px-2 py-1 text-xs text-err">読み込めません: {error}</div>
  {:else if binary}
    <div class="px-2 py-1 text-xs text-muted">バイナリファイルです</div>
  {:else if lines === null}
    <div class="px-2 py-1 text-xs text-muted">読み込み中…</div>
  {:else}
    <pre class="overflow-x-auto py-1 font-mono text-xs leading-5">{#each lines as text, i (i)}<div data-line={i + 1} class="flex {i + 1 === line ? 'bg-accent/15' : ''}"><span class="w-12 shrink-0 pr-3 text-right text-muted select-none">{i + 1}</span><span>{text}</span></div>{/each}</pre>
  {/if}
</div>
