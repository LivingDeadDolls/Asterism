<script lang="ts">
  import { enumOptions, nullable, type FieldKind, type Schema } from './schema';

  let {
    kind,
    schema,
    value,
    disabled,
    commit,
    choices,
  }: {
    kind: FieldKind;
    schema: Schema;
    value: unknown;
    disabled: boolean;
    commit: (v: unknown) => void;
    /** 1 行 1 値の欄で選べる値（列挙の配列のとき） */
    choices?: string[];
  } = $props();

  const input = 'w-full rounded border border-line bg-bg px-2 py-1 text-xs outline-none focus:border-accent disabled:opacity-60';

  const lines = (v: unknown) => (Array.isArray(v) ? v.join('\n') : '');
  const pairs = (v: unknown) =>
    Object.entries((v as Record<string, string>) ?? {})
      .map(([k, x]) => `${k}=${x}`)
      .join('\n');
  const parsePairs = (text: string) =>
    Object.fromEntries(
      text
        .split('\n')
        .filter((l) => l.includes('='))
        .map((l) => [l.slice(0, l.indexOf('=')).trim(), l.slice(l.indexOf('=') + 1).trim()]),
    );
</script>

{#if kind === 'enum'}
  <select class={input} {disabled} value={String(value)} onchange={(e) => commit(e.currentTarget.value)}>
    {#each enumOptions(schema) ?? [] as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
  </select>
{:else if kind === 'boolean'}
  <input type="checkbox" class="accent-accent" {disabled} checked={!!value} onchange={(e) => commit(e.currentTarget.checked)} />
{:else if kind === 'integer' || kind === 'number'}
  <input
    type="number"
    class={input}
    {disabled}
    step={kind === 'integer' ? 1 : 0.05}
    value={value as number}
    onchange={(e) => commit(kind === 'integer' ? parseInt(e.currentTarget.value, 10) : parseFloat(e.currentTarget.value))}
  />
{:else if kind === 'string'}
  <input
    class={input}
    {disabled}
    value={(value as string) ?? ''}
    placeholder={nullable(schema) ? '（未設定）' : ''}
    onchange={(e) => commit(e.currentTarget.value === '' && nullable(schema) ? null : e.currentTarget.value)}
  />
{:else if kind === 'string-list'}
  <textarea class="{input} font-mono" rows={choices ? Math.max(2, choices.length) : 2} {disabled} placeholder="1 行に 1 つ" value={lines(value)}
    onchange={(e) => commit(e.currentTarget.value.split('\n').map((s) => s.trim()).filter(Boolean))}
  ></textarea>
  {#if choices}<p class="mt-0.5 text-[11px] text-muted">選べる値: {choices.join(' / ')}（並びの順に出す）</p>{/if}
{:else if kind === 'string-map'}
  <textarea class="{input} font-mono" rows="2" {disabled} placeholder="KEY=VALUE を 1 行に 1 つ" value={pairs(value)}
    onchange={(e) => commit(parsePairs(e.currentTarget.value))}
  ></textarea>
{:else if kind === 'json'}
  <input class="{input} font-mono" {disabled} placeholder={'JSON（例: {"index": 1}）'} value={value === undefined ? '' : JSON.stringify(value)}
    onchange={(e) => {
      const text = e.currentTarget.value.trim();
      try {
        commit(text ? JSON.parse(text) : null);
      } catch {
        e.currentTarget.setCustomValidity('JSON として読めません');
        e.currentTarget.reportValidity();
      }
    }}
  />
{:else}
  <code class="text-xs text-muted">{JSON.stringify(value)}</code>
{/if}
