<script lang="ts">
  import { COMMANDS } from '../../domain/command-ids';
  import type { EditableLayer, Layer } from '../../domain/config/snapshot';
  import type { Keybinding } from '../../domain/config/types.gen';
  import { eventToKey } from '../../domain/keybinding';
  import LayerBadge from './LayerBadge.svelte';

  let {
    bindings,
    provenance,
    layer,
    disabled,
    setBinding,
  }: {
    bindings: Keybinding[];
    provenance: Record<string, Layer>;
    layer: EditableLayer;
    disabled: boolean;
    /** index はその階層のファイル内の位置。'+' は末尾に追加、null は削除 */
    setBinding: (index: number | '+', binding: Keybinding | null) => void;
  } = $props();

  const PATH = 'keybindings.bindings';
  // shortcut: 同じ階層のファイルに不正な行があると位置がずれる。ずれが問題になったら Rust 側で元の位置を返す
  const fileIndex = (i: number) => bindings.slice(0, i).filter((_, j) => provenance[`${PATH}[${j}]`] === layer).length;
  let draft = $state<Keybinding>({ key: '', command: 'panel.openChat', when: '' });

  function capture(e: KeyboardEvent) {
    if (['Meta', 'Control', 'Alt', 'Shift', 'Tab'].includes(e.key) || e.isComposing) return;
    e.preventDefault();
    e.stopPropagation();
    draft.key = eventToKey(e);
  }
  function add() {
    if (!draft.key) return;
    setBinding('+', { key: draft.key, command: draft.command, ...(draft.when ? { when: draft.when } : {}) });
    draft = { key: '', command: draft.command, when: '' };
  }
  const input = 'rounded border border-line bg-bg px-2 py-1 text-xs';
</script>

<section class="mt-2">
  <p class="mb-2 text-[11px] text-muted">全階層の割り当てを連結し、同じキーなら後（下）のものが勝ちます。command を <code>-</code> にすると割り当てを外せます。</p>
  <table class="w-full text-left text-xs">
    <thead class="text-[11px] text-muted"><tr><th>key</th><th>command</th><th>when</th><th>階層</th><th></th></tr></thead>
    <tbody>
      {#each bindings as b, i (i)}
        {@const from = provenance[`${PATH}[${i}]`] ?? 'default'}
        <tr class="border-b border-line/60">
          <td class="py-1 font-mono">{b.key}</td>
          <td class="font-mono">{b.command}</td>
          <td class="font-mono text-muted">{b.when ?? ''}</td>
          <td><LayerBadge layer={from} /></td>
          <td>
            {#if from === layer && !disabled}
              <button class="text-err" aria-label="削除" onclick={() => setBinding(fileIndex(i), null)}>✕</button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  <div class="mt-3 flex flex-wrap items-center gap-2">
    <input class="{input} w-36 font-mono" data-keycapture readonly placeholder="ここでキーを押す" value={draft.key} onkeydown={capture} {disabled} />
    <select class={input} bind:value={draft.command} {disabled}>
      {#each COMMANDS as c (c.id)}<option value={c.id}>{c.id} — {c.label}</option>{/each}
    </select>
    <input class="{input} w-44 font-mono" placeholder="when（任意）" bind:value={draft.when} {disabled} />
    <button class="rounded border border-line px-2 py-1 text-xs" onclick={add} disabled={disabled || !draft.key}>＋ {layer} に追加</button>
  </div>
</section>
