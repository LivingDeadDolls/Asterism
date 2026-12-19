<script lang="ts">
  import type { Layer } from '../../domain/config/snapshot';
  import FieldRow from './FieldRow.svelte';
  import LeafInput from './LeafInput.svelte';
  import { layerOf } from './provenance';
  import { useRowContext } from './row-context';
  import { deref, enumOptions, kindOf, summaryOf, titleOf, type Schema } from './schema';

  /**
   * JSON Schema の項目 1 つを、設定の 1 行にする。
   * 値を持つ項目は右端（複数行の欄は説明の下）に入力欄を置き、オブジェクト・マップ・配列は「今の値 ＞」で下の画面へ進む（open）。
   * commit は「この欄から見た相対パス」と値を受け取る。null は値を消して下の階層に戻す。
   */
  let {
    name,
    schema: raw,
    root,
    path,
    value,
    provenance,
    disabled,
    commit,
    open,
  }: {
    /** スキーマのキー（名前の無い項目はこれを出す） */
    name: string;
    schema: Schema;
    root: Schema;
    /** 来歴を引くための `a.b.c`。配列の要素の中では null */
    path: string | null;
    value: unknown;
    provenance: Record<string, Layer>;
    disabled: boolean;
    commit: (rel: string[], v: unknown) => void;
    /** 下の画面へ進む（オブジェクト・マップ・配列のとき） */
    open?: () => void;
  } = $props();

  const ctx = useRowContext();
  const schema = $derived(deref(raw, root));
  const kind = $derived(kindOf(raw, root));
  const from = $derived(path ? layerOf(provenance, path) : undefined);
  const nested = $derived(kind === 'object' || kind === 'object-map' || kind === 'object-list');
  const wide = $derived(kind === 'string-list' || kind === 'string-map' || kind === 'json');
</script>

<FieldRow
  label={titleOf(raw, root, name)}
  description={schema.description}
  {path}
  canReset={!nested && !!path && !!ctx && from === ctx.layer}
  onReset={() => commit([], null)}
  {wide}
  open={nested ? open : undefined}
  summary={summaryOf(kind, value)}
>
  {#if !nested}
    <LeafInput {kind} {schema} {value} {disabled} label={titleOf(raw, root, name)} commit={(v) => commit([], v)}
      choices={kind === 'string-list' ? (enumOptions(deref(schema.items, root)) ?? undefined) : undefined} ordered={!!raw['x-ordered']} />
  {/if}
</FieldRow>
