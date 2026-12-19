<script lang="ts">
  import { useApp } from '../../app/context';
  import { countChanges, type DiffLine, type FileDiff } from '../../domain/diff';

  // shortcut: 自前の簡易描画。シンタックスハイライトが要るときに @pierre/diffs へ差し替える
  let { diff, split, wrap }: { diff: FileDiff; split: boolean; wrap: boolean } = $props();

  const c = $derived(countChanges(diff));
  const { commands } = useApp();
  const tone = (t: DiffLine['type']) => (t === 'add' ? 'bg-ok/10 text-ok' : t === 'del' ? 'bg-err/10 text-err' : '');
  const sign = (t: DiffLine['type']) => (t === 'add' ? '+' : t === 'del' ? '-' : ' ');
</script>

<section class="mb-3 scroll-mt-3 overflow-hidden rounded-md border border-line font-mono text-xs" data-diff-path={diff.path}>
  <header class="flex gap-2 border-b border-line bg-raised px-3 py-1.5">
    <button class="flex-1 text-left hover:underline" title="{diff.path} を開く" onclick={() => commands.run('file.open', { path: diff.path })}>{diff.path}</button><span class="text-ok">+{c.add}</span><span class="text-err">−{c.del}</span>
  </header>
  {#each diff.hunks as h, hi (hi)}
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
