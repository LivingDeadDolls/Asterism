<script lang="ts">
  import { pieces, splitDescription } from './description';

  /**
   * 設定の説明。`…` は等幅で表示する。1 行目をいつも出し、2 行目以降（設定ファイルの書き方などの補足）は「詳しく」で開く。
   * 補足の無い長い説明は 2 行で切り、全文はツールチップに出す
   */
  let { text, class: klass = '' }: { text: string; class?: string } = $props();
  const d = $derived(splitDescription(text));
  let open = $state(false);
</script>

{#snippet rich(s: string)}{#each pieces(s) as p, i (i)}{#if p.code}<code class="rounded bg-raised px-1 font-mono text-[11px]">{p.text}</code>{:else}{p.text}{/if}{/each}{/snippet}

<div class="text-xs leading-snug text-muted {klass}">
  <p class={d.details ? '' : 'line-clamp-2'} title={d.details ? undefined : text}>
    {@render rich(d.summary)}{#if d.details}<button class="ml-1 text-accent hover:underline" aria-expanded={open} onclick={() => (open = !open)}>{open ? '閉じる' : '詳しく'}</button>{/if}
  </p>
  {#if open && d.details}<p class="mt-1 whitespace-pre-line">{@render rich(d.details)}</p>{/if}
</div>
