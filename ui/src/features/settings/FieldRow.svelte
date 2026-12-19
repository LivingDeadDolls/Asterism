<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import Menu from '../../components/Menu.svelte';
  import { useRowContext } from './row-context';

  /**
   * 設定項目の 1 行。左に太字の名前とその下に灰色の説明、右端に操作する部品。
   * キー（path）は名前にマウスを乗せたときだけ出す。wide は部品を説明の下に全幅で置く（複数行の欄）。
   * open があれば右端は「今の値 ＞」になり、押すと下の画面へ進む
   */
  let {
    label,
    description,
    path,
    canReset = false,
    onReset,
    wide = false,
    open,
    summary = '',
    children,
  }: {
    label: string;
    description?: string;
    /** `terminal.font_size` のようなキー。配列の要素の中の項目は持たない */
    path?: string | null;
    /** この画面の階層で値を決めているか（↻ で消せる） */
    canReset?: boolean;
    onReset?: () => void;
    wide?: boolean;
    open?: () => void;
    summary?: string;
    children?: Snippet;
  } = $props();

  const ctx = useRowContext();
  const repos = $derived(path && ctx ? ctx.overridesOf(path) : []);
</script>

<div role="group" aria-label={label} class="group/row px-4 py-3">
  <div class="flex items-center gap-4">
    <div class="min-w-0 flex-1">
      <div class="flex flex-wrap items-center gap-1.5">
        <span class="text-[13px] font-semibold" title={path ?? undefined}>{label}</span>
        {#if canReset && onReset}
          <button
            class="grid size-5 place-items-center rounded text-muted opacity-0 group-focus-within/row:opacity-100 group-hover/row:opacity-100 hover:bg-raised hover:text-fg focus-visible:opacity-100"
            aria-label="{label} をリセット"
            title={ctx?.layer === 'repo' ? 'このプロジェクトの値を削除して、グローバルの値に戻す' : '既定に戻す'}
            onclick={onReset}><Icon name="reset" size={12} /></button
          >
        {/if}
        {#if repos.length === 1}
          <button class="rounded-full border border-accent/40 px-1.5 text-[10px] leading-4 text-accent hover:bg-accent/10" title="{repos[0].name} のプロジェクトの設定を開く"
            onclick={() => ctx?.openProject(repos[0])}>{repos[0].name} で上書き中</button>
        {:else if repos.length > 1}
          <Menu label="上書きしているプロジェクト" class="rounded-full border border-accent/40 px-1.5 text-[10px] leading-4 text-accent hover:bg-accent/10"
            items={repos.map((r) => ({ label: r.name, run: () => ctx?.openProject(r) }))}>
            {#snippet button()}{repos.length} 件のプロジェクトで上書き中{/snippet}
          </Menu>
        {/if}
      </div>
      {#if description && description !== label}<p class="mt-0.5 line-clamp-2 text-xs leading-snug text-muted" title={description}>{description}</p>{/if}
    </div>
    {#if open}
      <button class="flex max-w-[45%] shrink-0 items-center gap-1 rounded px-1 py-0.5 text-xs text-muted hover:bg-raised hover:text-fg" aria-label="{label} を開く" onclick={open}>
        <span class="truncate">{summary}</span><Icon name="chevron-right" size={14} />
      </button>
    {:else if !wide && children}
      <div class="flex shrink-0 items-center">{@render children()}</div>
    {/if}
  </div>
  {#if wide && children}<div class="mt-2">{@render children()}</div>{/if}
</div>
