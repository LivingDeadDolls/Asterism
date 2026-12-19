<script lang="ts">
  import Switch from '../../components/Switch.svelte';
  import { choiceRows, moveChoice, toggleChoice } from './choice-list';
  import { enumOptions, nullable, type FieldKind, type Schema } from './schema';

  let {
    kind,
    schema,
    value,
    disabled,
    label,
    commit,
    choices,
    ordered = false,
  }: {
    kind: FieldKind;
    schema: Schema;
    value: unknown;
    disabled: boolean;
    /** 読み上げに使う項目の名前 */
    label: string;
    commit: (v: unknown) => void;
    /** 選べる値（列挙の配列のとき）。チェックボックスで選ぶ */
    choices?: { value: string; label: string }[];
    /** 選んだ値の順番に意味がある（↑↓ で並べ替える） */
    ordered?: boolean;
  } = $props();

  // 行の右端に置く欄は幅を決める。複数行の欄（説明の下に置く）は全幅
  const box = 'rounded-md border border-line bg-bg px-2 py-1 text-xs outline-none focus:border-accent disabled:opacity-60';
  const input = `w-full ${box}`;
  const side = `w-56 ${box}`;
  const arrow = 'grid size-5 place-items-center rounded text-muted hover:bg-raised hover:text-fg disabled:opacity-30';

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
  <select class={side} {disabled} aria-label={label} value={String(value)} onchange={(e) => commit(e.currentTarget.value)}>
    {#each enumOptions(schema) ?? [] as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
  </select>
{:else if kind === 'boolean'}
  <Switch checked={!!value} {disabled} {label} onchange={commit} />
{:else if kind === 'integer' || kind === 'number'}
  <input
    type="number"
    class="w-28 text-right {box}"
    aria-label={label}
    {disabled}
    step={kind === 'integer' ? 1 : 0.05}
    value={value as number}
    onchange={(e) => commit(kind === 'integer' ? parseInt(e.currentTarget.value, 10) : parseFloat(e.currentTarget.value))}
  />
  {#if schema['x-unit']}<span class="ml-1.5 text-xs text-muted">{schema['x-unit']}</span>{/if}
{:else if kind === 'string'}
  <input
    class={side}
    aria-label={label}
    {disabled}
    value={(value as string) ?? ''}
    placeholder={nullable(schema) ? '（未設定）' : ''}
    onchange={(e) => commit(e.currentTarget.value === '' && nullable(schema) ? null : e.currentTarget.value)}
  />
{:else if kind === 'string-list' && choices}
  {@const list = Array.isArray(value) ? (value as string[]) : []}
  <div role="group" aria-label={label} class="flex flex-col">
    {#each choiceRows(list, choices, ordered) as row (row.value)}
      <div class="flex items-center gap-1 py-0.5 text-xs">
        <label class="flex flex-1 items-center gap-2">
          <input type="checkbox" checked={row.on} {disabled} onchange={(e) => commit(toggleChoice(list, row.value, e.currentTarget.checked))} />{row.label}
        </label>
        {#if ordered && row.on}
          <button class={arrow} aria-label="{row.label} を上へ" disabled={disabled || row.first} onclick={() => commit(moveChoice(list, row.value, -1))}>↑</button>
          <button class={arrow} aria-label="{row.label} を下へ" disabled={disabled || row.last} onclick={() => commit(moveChoice(list, row.value, 1))}>↓</button>
        {/if}
      </div>
    {/each}
  </div>
{:else if kind === 'string-list'}
  <textarea class="{input} font-mono" rows="2" aria-label={label} {disabled} placeholder="1 行に 1 つ" value={lines(value)}
    onchange={(e) => commit(e.currentTarget.value.split('\n').map((s) => s.trim()).filter(Boolean))}
  ></textarea>
{:else if kind === 'string-map'}
  <textarea class="{input} font-mono" rows="2" aria-label={label} {disabled} placeholder="KEY=VALUE を 1 行に 1 つ" value={pairs(value)}
    onchange={(e) => commit(parsePairs(e.currentTarget.value))}
  ></textarea>
{:else if kind === 'json'}
  <input class="{input} font-mono" aria-label={label} {disabled} placeholder={'JSON（例: {"index": 1}）'} value={value === undefined ? '' : JSON.stringify(value)}
    onchange={(e) => {
      const text = e.currentTarget.value.trim();
      try {
        commit(text ? JSON.parse(text) : null);
      } catch {
        e.currentTarget.setCustomValidity('JSON として解析できません');
        e.currentTarget.reportValidity();
      }
    }}
  />
{:else}
  <code class="text-xs text-muted">{JSON.stringify(value)}</code>
{/if}
