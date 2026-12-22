<script lang="ts">
  import { toTomlText } from '../../domain/toml-text';
  import { HELP_IMAGES } from './help-images';
  import type { SettingsInspector } from './inspector.svelte';
  import LayerBadge from './LayerBadge.svelte';
  import { enumOptions, type Schema } from './schema';

  /** 設定のポップアップの右列。選んでいる（マウスを乗せている）項目の説明 */
  let { inspector, category, categorySchema }: { inspector: SettingsInspector; category: string; categorySchema: Schema | null } = $props();

  const field = $derived(inspector.shown);
  const image = $derived(field ? HELP_IMAGES[field.path] : undefined);
  const options = $derived(field ? enumOptions(field.schema) : null);
  const def = $derived(field && 'default' in field.schema ? (field.schema as { default: unknown }).default : undefined);
  // 配列の要素の中の項目は、キーの道筋を持たない（名前だけ）のでコピーしない
  const copyable = $derived(!!field && field.path.includes('.') && field.value !== undefined && field.value !== null);
  let copied = $state<string | null>(null);
  async function copy() {
    if (!field) return;
    await navigator.clipboard.writeText(toTomlText(field.path.split('.'), field.value));
    copied = field.path;
  }
  const show = (v: unknown) => (v === undefined || v === null ? '（なし）' : typeof v === 'string' ? v : JSON.stringify(v));
</script>

<aside class="flex h-full flex-col overflow-y-auto p-4 text-xs" aria-live="polite" aria-label="設定項目の説明">
  {#if field}
    {#if image}
      <img src={image} alt="{field.path} で変わる画面の部分" class="mb-3 w-full rounded-md border border-line" />
    {/if}
    <h3 class="font-mono text-sm break-all">{field.path}</h3>
    {#if field.from}<div class="mt-1.5 flex items-center gap-1.5 text-muted">値を決めている階層 <LayerBadge layer={field.from} /></div>{/if}
    <p class="mt-3 leading-relaxed">{field.schema.description ?? '説明はありません'}</p>
    <dl class="mt-4 grid grid-cols-[auto_1fr] gap-x-3 gap-y-1.5">
      <dt class="text-muted">今の値</dt>
      <dd class="font-mono break-all">{show(field.value)}</dd>
      {#if def !== undefined}
        <dt class="text-muted">既定値</dt>
        <dd class="font-mono break-all">{show(def)}</dd>
      {/if}
      {#if options}
        <dt class="text-muted">選べる値</dt>
        <dd class="flex flex-col gap-0.5">{#each options as o (o.value)}<span>{o.label}</span>{/each}</dd>
      {/if}
    </dl>
    {#if copyable}
      <button class="mt-4 rounded border border-line px-2 py-1 text-xs hover:bg-raised" onclick={copy}>TOML でコピー</button>
      {#if copied === field.path}<span class="ml-2 text-[11px] text-muted" role="status">コピーしました</span>{/if}
    {/if}
  {:else}
    <h3 class="font-mono text-sm">{category}</h3>
    <p class="mt-2 leading-relaxed text-muted">{categorySchema?.description ?? ''}</p>
    <p class="mt-4 leading-relaxed text-muted">項目にマウスを乗せるか選ぶと、ここに説明が出ます。</p>
  {/if}
</aside>
