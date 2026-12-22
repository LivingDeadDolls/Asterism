<script lang="ts">
  import { useApp } from '../../app/context';
  import type { EditableLayer, Layer } from '../../domain/config/snapshot';
  import type { Keybinding } from '../../domain/config/types.gen';
  import { eventToKey, isModifierOnly } from '../../domain/keybinding';
  import { whenError } from '../../domain/when';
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
  const { commands } = useApp();
  // 割り当てられるコマンドは登録簿から出す（画面のコマンドと core のコマンド）
  const choices = commands.all();
  let draft = $state<Keybinding>({ key: '', command: 'panel.openChat', when: '' });
  let argsText = $state('');
  const draftWhenError = $derived(draft.when ? whenError(draft.when) : null);
  const argsError = $derived.by(() => {
    if (!argsText.trim()) return null;
    try {
      const v = JSON.parse(argsText);
      return v && typeof v === 'object' && !Array.isArray(v) ? null : 'args は JSON のオブジェクトで書く';
    } catch {
      return 'args を JSON として読めない';
    }
  });

  // 1 秒以内に続けて押したキーは 2 段目として足す（`cmd+k cmd+s`）
  let lastCapture = 0;
  function capture(e: KeyboardEvent) {
    if (isModifierOnly(e.key) || e.key === 'Tab' || e.isComposing) return;
    e.preventDefault();
    e.stopPropagation();
    const now = Date.now();
    const key = eventToKey(e);
    draft.key = draft.key && !draft.key.includes(' ') && now - lastCapture < 1000 ? `${draft.key} ${key}` : key;
    lastCapture = now;
  }
  function add() {
    if (!draft.key || draftWhenError || argsError) return;
    const args = argsText.trim() ? JSON.parse(argsText) : undefined;
    setBinding('+', { key: draft.key, command: draft.command, ...(args ? { args } : {}), ...(draft.when ? { when: draft.when } : {}) });
    draft = { key: '', command: draft.command, when: '' };
    argsText = '';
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
          <td class="font-mono">{b.command}{#if b.args}<span class="text-muted"> {JSON.stringify(b.args)}</span>{/if}</td>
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
      {#each choices as c (c.id)}<option value={c.id}>{c.id} — {c.title}</option>{/each}
      <option value="-">- — 割り当てを外す</option>
    </select>
    <input class="{input} w-32 font-mono" placeholder={'args（任意。{"index":1}）'} bind:value={argsText} {disabled} />
    <input class="{input} w-44 font-mono" placeholder="when（任意）" bind:value={draft.when} {disabled} />
    <button class="rounded border border-line px-2 py-1 text-xs" onclick={add} disabled={disabled || !draft.key || !!draftWhenError || !!argsError}>＋ {layer} に追加</button>
  </div>
  {#if draftWhenError || argsError}<p class="mt-1 text-[11px] text-err">{draftWhenError ?? argsError}</p>{/if}
</section>
