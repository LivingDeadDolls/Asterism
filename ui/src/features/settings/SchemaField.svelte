<script lang="ts">
  import type { EditableLayer, Layer } from '../../domain/config/snapshot';
  import FieldRow from './FieldRow.svelte';
  import LeafInput from './LeafInput.svelte';
  import { layerOf } from './provenance';
  import { deref, enumOptions, kindOf, type Schema } from './schema';
  import SchemaField from './SchemaField.svelte';

  /**
   * JSON Schema から入力欄を組み立てる（再帰）。
   * commit は「この欄から見た相対パス」と値を受け取る。null は値を消して下の階層に戻す。
   */
  let {
    label,
    schema: raw,
    root,
    path,
    value,
    provenance,
    layer,
    disabled,
    commit,
  }: {
    label: string;
    schema: Schema;
    root: Schema;
    /** 来歴を引くための `a.b.c`。配列の要素の中では null */
    path: string | null;
    value: unknown;
    provenance: Record<string, Layer>;
    layer: EditableLayer;
    disabled: boolean;
    commit: (rel: string[], v: unknown) => void;
  } = $props();

  const schema = $derived(deref(raw, root));
  const kind = $derived(kindOf(raw, root));
  const from = $derived(path ? layerOf(provenance, path) : undefined);
  const obj = $derived((value ?? {}) as Record<string, unknown>);
  const list = $derived((Array.isArray(value) ? value : []) as Record<string, unknown>[]);
  const child = (key: string) => (path ? `${path}.${key}` : null);
  // 右の説明欄に出す情報（配列の要素の中の項目はキーを持たないので、項目名だけで出す）
  const info = $derived({ path: path ?? label, schema: { ...schema, description: schema.description ?? raw.description }, value, from });

  let newKey = $state('');

  const plain = () => structuredClone($state.snapshot(list));
  /** i 番目を to 番目へ動かした配列 */
  function moved(i: number, to: number) {
    const next = plain();
    const [item] = next.splice(i, 1);
    next.splice(to, 0, item);
    return next;
  }
  /** 足す行: 必ず要る文字の項目だけを空で入れる（例: メニューの行の command） */
  function blankItem(): Record<string, unknown> {
    const item = deref(schema.items, root) as Schema & { required?: string[] };
    return Object.fromEntries((item.required ?? []).map((k) => [k, '']));
  }

  function setInItem(i: number, rel: string[], v: unknown) {
    const next = structuredClone($state.snapshot(list));
    let target: Record<string, unknown> = next[i];
    rel.slice(0, -1).forEach((k) => (target = (target[k] ??= {}) as Record<string, unknown>));
    if (v === null) delete target[rel.at(-1)!];
    else target[rel.at(-1)!] = v;
    commit([], next);
  }
</script>

{#if kind === 'object'}
  <fieldset class="mt-2 rounded-md border border-line px-3 pb-1">
    <legend class="px-1 font-mono text-xs text-muted">{label}{schema.description ? ` — ${schema.description}` : ''}</legend>
    {#each Object.entries(schema.properties ?? {}) as [key, sub] (key)}
      <SchemaField label={key} schema={sub} {root} path={child(key)} value={obj[key]} {provenance} {layer} {disabled}
        commit={(rel, v) => commit([key, ...rel], v)} />
    {/each}
  </fieldset>
{:else if kind === 'object-map'}
  <fieldset class="mt-2 rounded-md border border-line px-3 pb-2">
    <legend class="px-1 font-mono text-xs text-muted">{label}{schema.description ? ` — ${schema.description}` : ''}</legend>
    {#each Object.entries(obj) as [key, entry] (key)}
      <SchemaField label={key} schema={schema.additionalProperties as Schema} {root} path={child(key)} value={entry} {provenance} {layer} {disabled}
        commit={(rel, v) => commit([key, ...rel], v)} />
    {/each}
    <form class="mt-2 flex gap-2" onsubmit={(e) => { e.preventDefault(); if (newKey) commit([newKey], {}); newKey = ''; }}>
      <input class="rounded border border-line bg-bg px-2 py-1 text-xs" placeholder="追加するキー" bind:value={newKey} {disabled} />
      <button class="rounded border border-line px-2 text-xs" {disabled}>追加</button>
    </form>
  </fieldset>
{:else if kind === 'object-list'}
  <FieldRow {label} description={schema.description} {from} {info} canReset={!!path && from === layer} onReset={() => commit([], null)}>
    {#each list as item, i (i)}
      <div class="mb-2 rounded border border-line px-2">
        {#each Object.entries(deref(schema.items, root).properties ?? {}) as [key, sub] (key)}
          <SchemaField label={key} schema={sub} {root} path={null} value={item[key]} {provenance} {layer} {disabled}
            commit={(rel, v) => setInItem(i, [key, ...rel], v)} />
        {/each}
        <div class="mb-1 flex gap-3 text-[11px]">
          <button class="text-muted hover:text-fg disabled:opacity-40" disabled={disabled || i === 0} onclick={() => commit([], moved(i, i - 1))}>↑ 上へ</button>
          <button class="text-muted hover:text-fg disabled:opacity-40" disabled={disabled || i === list.length - 1} onclick={() => commit([], moved(i, i + 1))}>↓ 下へ</button>
          <button class="text-err" {disabled} onclick={() => commit([], list.filter((_, j) => j !== i))}>この項目を削除</button>
        </div>
      </div>
    {/each}
    <button class="rounded border border-line px-2 py-1 text-xs" {disabled} onclick={() => commit([], [...plain(), blankItem()])}>＋ 項目を足す</button>
    <p class="mt-1 text-[11px] text-muted">並びを変える・足すと、この配列を書き込む階層にまとめて書きます（配列は後の階層が丸ごと置き換える）。</p>
  </FieldRow>
{:else}
  <FieldRow {label} description={schema.description} {from} {info} canReset={!!path && from === layer} onReset={() => commit([], null)}>
    <LeafInput {kind} {schema} {value} {disabled} commit={(v) => commit([], v)}
      choices={kind === 'string-list' ? enumOptions(deref(schema.items, root))?.map((o) => o.value) : undefined} />
  </FieldRow>
{/if}
