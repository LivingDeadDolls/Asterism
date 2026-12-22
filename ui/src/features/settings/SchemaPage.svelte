<script lang="ts" module>
  /** マップの 1 件の右端に出す要約（表示名・コマンドがあればそれ） */
  function summaryText(entry: unknown): string {
    const e = (entry ?? {}) as Record<string, unknown>;
    const s = e.label ?? e.title ?? e.command;
    return typeof s === 'string' ? s : '';
  }
</script>

<script lang="ts">
  import { useApp } from '../../app/context';
  import type { Layer } from '../../domain/config/snapshot';
  import Description from './Description.svelte';
  import FieldRow from './FieldRow.svelte';
  import { itemTitle } from './list-item-title';
  import { useRowContext } from './row-context';
  import { blankValue, deref, kindOf, titleOf, type Schema } from './schema';
  import SchemaField from './SchemaField.svelte';
  import SettingsSection from './SettingsSection.svelte';

  /**
   * 設定の 1 画面。オブジェクトは、値を持つ項目を「基本」の枠に、オブジェクトの項目をそれぞれの見出しの枠に並べる。
   * マップはキーごとの行（押すとその中へ）と追加の欄、配列は要素ごとの枠（並べ替え・削除）と追加のボタン。
   * commit は「この画面から見た相対パス」と値、open は下の画面への相対パスを受け取る
   */
  let {
    schema: raw,
    root,
    path,
    value,
    provenance,
    disabled,
    commit,
    open,
    show = () => true,
    skip = [],
    basic,
  }: {
    schema: Schema;
    root: Schema;
    /** この画面の `a.b` */
    path: string;
    value: unknown;
    provenance: Record<string, Layer>;
    disabled: boolean;
    commit: (rel: string[], v: unknown) => void;
    open: (rel: string[]) => void;
    /** 出す項目（検索とプロジェクトの設定で絞る。オブジェクトの直下の項目だけ） */
    show?: (key: string) => boolean;
    /** 呼び出し側が自分で並べる項目 */
    skip?: string[];
    /** 値を持つ項目の枠の見出し（省略すると、ほかに見出しの枠があるときだけ「基本」） */
    basic?: string;
  } = $props();

  const { commands } = useApp();
  const ctx = useRowContext();
  const schema = $derived(deref(raw, root));
  const kind = $derived(kindOf(raw, root));
  const obj = $derived((value ?? {}) as Record<string, unknown>);
  const list = $derived((Array.isArray(value) ? value : []) as Record<string, unknown>[]);
  const entries = $derived(Object.entries(schema.properties ?? {}).filter(([k]) => !skip.includes(k) && show(k)));
  const rows = $derived(entries.filter(([, s]) => kindOf(s, root) !== 'object'));
  const groups = $derived(entries.filter(([, s]) => kindOf(s, root) === 'object'));

  let newKey = $state('');
  const plain = () => structuredClone($state.snapshot(list));
  /** i 番目を to 番目へ動かした配列 */
  function moved(i: number, to: number) {
    const next = plain();
    const [item] = next.splice(i, 1);
    next.splice(to, 0, item);
    return next;
  }
  function setInItem(i: number, rel: string[], v: unknown) {
    const next = plain();
    let target: Record<string, unknown> = next[i];
    rel.slice(0, -1).forEach((k) => (target = (target[k] ??= {}) as Record<string, unknown>));
    if (v === null) delete target[rel.at(-1)!];
    else target[rel.at(-1)!] = v;
    commit([], next);
  }
  const button = 'rounded-md border border-line px-2 py-1 text-xs hover:bg-raised disabled:opacity-40';
</script>

{#snippet field(key: string, sub: Schema, val: unknown, base: string[])}
  <SchemaField name={key} schema={sub} {root} path={[path, ...base, key].join('.')} value={val} {provenance} {disabled}
    commit={(rel, v) => commit([...base, key, ...rel], v)} open={() => open([...base, key])} />
{/snippet}

{#if kind === 'object'}
  {#if rows.length}
    <SettingsSection title={basic ?? (groups.length ? '基本' : undefined)}>
      {#each rows as [key, sub] (key)}{@render field(key, sub, obj[key], [])}{/each}
    </SettingsSection>
  {/if}
  {#each groups as [key, sub] (key)}
    {@const inner = (obj[key] ?? {}) as Record<string, unknown>}
    <SettingsSection title={titleOf(sub, root, key)}>
      {#each Object.entries(deref(sub, root).properties ?? {}) as [k, s] (k)}{@render field(k, s, inner[k], [key])}{/each}
    </SettingsSection>
  {/each}
{:else if kind === 'object-map'}
  {#if schema.description}<Description text={schema.description} class="mb-3" />{/if}
  <SettingsSection>
    {#each Object.entries(obj) as [key, entry] (key)}
      <FieldRow label={key} path="{path}.{key}" open={() => open([key])} summary={summaryText(entry)} />
    {/each}
    <form class="flex gap-2 px-4 py-3" onsubmit={(e) => { e.preventDefault(); if (newKey && !(newKey in obj)) commit([newKey], blankValue(schema.additionalProperties as Schema, root)); newKey = ''; }}>
      <input class="w-56 rounded-md border border-line bg-bg px-2 py-1 text-xs outline-none focus:border-accent" placeholder="追加する名前" aria-label="追加する名前" bind:value={newKey} {disabled} />
      <button class={button} {disabled}>追加</button>
    </form>
  </SettingsSection>
{:else if kind === 'object-list'}
  {@const item = deref(schema.items, root)}
  {#if schema.description}<Description text={schema.description} class="mb-3" />{/if}
  {#each list as entry, i (i)}
    <SettingsSection title={itemTitle(entry, item, root, `${titleOf(raw, root, '')} ${i + 1}`, (id) => commands.get(id)?.title)}>
      {#each Object.entries(item.properties ?? {}) as [key, sub] (key)}
        <SchemaField name={key} schema={sub} {root} path={null} value={entry[key]} {provenance} {disabled} commit={(rel, v) => setInItem(i, [key, ...rel], v)} />
      {/each}
      <div class="flex gap-2 px-4 py-2">
        <button class={button} disabled={disabled || i === 0} onclick={() => commit([], moved(i, i - 1))}>↑ 上へ</button>
        <button class={button} disabled={disabled || i === list.length - 1} onclick={() => commit([], moved(i, i + 1))}>↓ 下へ</button>
        <button class="{button} ml-auto text-err" {disabled} onclick={() => commit([], list.filter((_, j) => j !== i))}>削除</button>
      </div>
    </SettingsSection>
  {/each}
  <button class={button} {disabled} onclick={() => commit([], [...plain(), blankValue(schema.items ?? {}, root)])}>追加</button>
  <!-- 配列は階層ごとに丸ごと置き換わる（つなげるのはキー割り当てだけ。merge.rs の CONCAT_PATHS） -->
  <p class="mt-1 text-[11px] text-muted">
    {ctx?.layer === 'repo' ? 'このプロジェクトでは、グローバルの設定の一覧の代わりにこの一覧を使います。' : 'プロジェクトの設定に同じ一覧があると、この一覧は使われません。'}
  </p>
{/if}
