<script lang="ts">
  import { useApp } from '../../app/context';
  import { fileIndexOf } from '../../domain/config/file-index';
  import type { ConfigWarning, EditableLayer, Layer } from '../../domain/config/snapshot';
  import type { Keybinding } from '../../domain/config/types.gen';
  import { eventToKey, isModifierOnly, keyLabel, keyOverlaps } from '../../domain/keybinding';
  import { matchesQuery } from '../../domain/palette';
  import { whenError } from '../../domain/when';
  import type { CommandArgs } from '../../domain/command';
  import { bindingChoices, bindingTitle, UNBIND_TITLE } from './binding-command';
  import LayerBadge from './LayerBadge.svelte';

  /**
   * キー割り当ての一覧。検索（文字か、押したキー）、重なりの印、書き込む階層の行の when の編集、
   * ほかの階層の行を書き込む階層で上書きするための下書き、新しい割り当ての記録と追加。
   */
  let {
    bindings,
    provenance,
    warnings,
    layer,
    disabled,
    setBinding,
  }: {
    bindings: Keybinding[];
    provenance: Record<string, Layer>;
    /** 解決の警告（捨てた不正な行も、ファイルの位置に数える） */
    warnings: ConfigWarning[];
    layer: EditableLayer;
    disabled: boolean;
    /** index はその階層のファイル内の位置。'+' は末尾に追加、null は削除 */
    setBinding: (index: number | '+', binding: Keybinding | null) => void;
  } = $props();

  const PATH = 'keybindings.bindings';
  const fromOf = (i: number): Layer => provenance[`${PATH}[${i}]`] ?? 'default';
  const fileIndex = (i: number) => fileIndexOf(PATH, i, provenance, layer, warnings);
  const { commands } = useApp();
  let draft = $state<Keybinding>({ key: '', command: 'panel.openChat', when: '' });
  // 割り当てられるコマンドは登録簿から出す（画面のコマンドと core のコマンド。パレットに出るものだけ）
  const choices = $derived(bindingChoices(commands.all(), draft.command));
  let argsText = $state('');
  const draftWhenError = $derived(draft.when ? whenError(draft.when) : null);
  const argsError = $derived.by(() => {
    if (!argsText.trim()) return null;
    try {
      const v = JSON.parse(argsText);
      return v && typeof v === 'object' && !Array.isArray(v) ? null : '引数は JSON のオブジェクトで指定してください';
    } catch {
      return '引数を JSON として解析できません';
    }
  });

  // 1 秒以内に続けて押したキーは 2 段目として足す（`cmd+k cmd+s`）
  let lastCapture = 0;
  /** 押したキーを、今の値に足すか置き換える */
  function nextKey(e: KeyboardEvent, current: string | null): string | null {
    if (isModifierOnly(e.key) || e.key === 'Tab' || e.isComposing) return null;
    e.preventDefault();
    e.stopPropagation();
    const now = Date.now();
    const key = eventToKey(e);
    const next = current && !current.includes(' ') && now - lastCapture < 1000 ? `${current} ${key}` : key;
    lastCapture = now;
    return next;
  }
  function capture(e: KeyboardEvent) {
    draft.key = nextKey(e, draft.key) ?? draft.key;
  }
  function add() {
    if (!draft.key || draftWhenError || argsError) return;
    const args = argsText.trim() ? JSON.parse(argsText) : undefined;
    setBinding('+', { key: draft.key, command: draft.command, ...(args ? { args } : {}), ...(draft.when ? { when: draft.when } : {}) });
    draft = { key: '', command: draft.command, when: '' };
    argsText = '';
  }
  const input = 'rounded border border-line bg-bg px-2 py-1 text-xs';

  // 検索: 文字（キー・コマンド ID と名前・when・args）か、押したキー（「キーで探す」を押してから）
  let query = $state('');
  let keyQuery = $state<string | null>(null);
  let recording = $state(false);
  const overlaps = $derived(keyOverlaps(bindings));
  const titleOf = (b: Keybinding) => bindingTitle(b.command, b.args as CommandArgs | undefined, (id) => commands.get(id));
  const normalized = (key: string) => key.trim().split(/\s+/).join(' ');
  const shown = $derived(
    bindings
      .map((b, i) => ({ b, i }))
      .filter(({ b }) =>
        recording
          ? !keyQuery || normalized(b.key).startsWith(keyQuery)
          : matchesQuery(query, b.key, keyLabel(b.key), b.command, titleOf(b), b.when ?? '', b.args ? JSON.stringify(b.args) : ''),
      ),
  );
  function recordSearch(e: KeyboardEvent) {
    keyQuery = nextKey(e, keyQuery) ?? keyQuery;
  }

  // when の編集（書き込む階層の行だけ）。壊れた式は書かない
  let whenDraft = $state<Record<number, string>>({});
  const whenDraftError = (i: number) => (whenDraft[i]?.trim() ? whenError(whenDraft[i]) : null);
  function saveWhen(i: number, b: Keybinding) {
    const next = whenDraft[i];
    if (next === undefined || whenDraftError(i)) return;
    delete whenDraft[i];
    if (next.trim() === (b.when ?? '')) return;
    const { when: _old, ...rest } = b;
    setBinding(fileIndex(i), next.trim() ? { ...rest, when: next.trim() } : rest);
  }
  /** ほかの階層の行を、書き込む階層で上書きするための下書きにする（同じキーと条件で後に足すと勝つ） */
  function overrideDraft(b: Keybinding) {
    draft = { key: b.key, command: b.command, when: b.when ?? '' };
    argsText = b.args ? JSON.stringify(b.args) : '';
  }
  const otherKeys = (js: number[]) => js.map((j) => `${keyLabel(bindings[j].key)} → ${titleOf(bindings[j])}（条件: ${bindings[j].when ?? 'なし'}）`).join('\n');
</script>

<section class="mt-2">
  <p class="mb-2 text-[11px] text-muted">キーと条件が同じ割り当ては、下のものが優先されます。コマンドに「{UNBIND_TITLE}」を選択すると、そのキーを無効にできます。</p>
  <div class="mb-2 flex items-center gap-2">
    {#if recording}
      <input class="{input} w-56 font-mono" data-keycapture readonly aria-label="押したキーで検索" placeholder="キーを押してください" value={keyQuery ?? ''} onkeydown={recordSearch} />
    {:else}
      <input class="{input} w-56" type="search" aria-label="キー割り当てを検索" placeholder="キー・コマンド・条件で検索" bind:value={query} />
    {/if}
    <button
      class="rounded border px-2 py-1 text-xs {recording ? 'border-accent text-accent' : 'border-line'}"
      aria-pressed={recording}
      onclick={() => {
        recording = !recording;
        keyQuery = null;
      }}>キーで検索</button
    >
    <span class="text-[11px] text-muted">{shown.length} / {bindings.length} 件</span>
  </div>
  <table class="w-full text-left text-xs">
    <thead class="text-[11px] text-muted"><tr><th>キー</th><th>コマンド</th><th>条件</th><th>設定元</th><th>競合</th><th></th></tr></thead>
    <tbody>
      {#each shown as { b, i } (i)}
        {@const from = fromOf(i)}
        {@const o = overlaps[i]}
        {@const editable = from === layer && !disabled}
        <tr class="border-b border-line/60 {o.shadowedBy !== undefined ? 'opacity-50' : ''}">
          <td class="py-1 font-mono" title={b.key}>{keyLabel(b.key)}</td>
          <td class="py-1">
            <div>{titleOf(b)}</div>
            <div class="font-mono text-[10px] text-muted">{b.command}{#if b.args}{' '}{JSON.stringify(b.args)}{/if}</div>
          </td>
          <td class="font-mono text-muted">
            {#if editable}
              <input
                class="w-full rounded border bg-transparent px-1 focus:border-accent {whenDraftError(i) ? 'border-err' : 'border-transparent hover:border-line'}"
                aria-label="{b.key} の条件"
                placeholder="（条件なし）"
                title={whenDraftError(i) ?? ''}
                value={whenDraft[i] ?? b.when ?? ''}
                oninput={(e) => (whenDraft[i] = e.currentTarget.value)}
                onblur={() => saveWhen(i, b)}
                onkeydown={(e) => e.key === 'Enter' && saveWhen(i, b)}
              />
            {:else}{b.when ?? ''}{/if}
          </td>
          <td><LayerBadge layer={from} /></td>
          <td class="text-[11px] whitespace-nowrap">
            {#if o.shadowedBy !== undefined}
              <span class="text-muted" title="キーと条件が同じ、下の割り当て（{titleOf(bindings[o.shadowedBy])}）が優先されます">上書きされています</span>
            {:else if o.prefixOf.length}
              <span class="text-warn" title="2 段階のキーの 1 打目のため、単独では効きません:&#10;{otherKeys(o.prefixOf)}">⚠ 2 段階の 1 打目</span>
            {:else if o.sameKey.length}
              <span class="text-warn" title="条件で使い分けている同じキー:&#10;{otherKeys(o.sameKey)}">⚠ 同じキー {o.sameKey.length + 1} 件</span>
            {/if}
          </td>
          <td class="whitespace-nowrap">
            {#if editable}
              <button class="text-err" aria-label="削除" onclick={() => setBinding(fileIndex(i), null)}>✕</button>
            {:else if !disabled}
              <button class="text-[11px] text-muted hover:text-fg" title="下の欄にコピーします。保存先に同じキーと条件で追加すると、こちらが優先されます" onclick={() => overrideDraft(b)}>上書き</button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  <div class="mt-3 flex flex-wrap items-center gap-2">
    <input class="{input} w-36 font-mono" data-keycapture readonly placeholder="キーを押してください" value={draft.key} onkeydown={capture} {disabled} />
    <select class={input} aria-label="コマンド" title={draft.command} bind:value={draft.command} {disabled}>
      {#each choices as c (c.id)}<option value={c.id}>{c.title}</option>{/each}
      <option value="-">{UNBIND_TITLE}</option>
    </select>
    <input class="{input} w-32 font-mono" aria-label="引数" placeholder={'引数（任意。例: {"index":1}）'} bind:value={argsText} {disabled} />
    <input class="{input} w-44 font-mono" placeholder="条件（任意）" bind:value={draft.when} {disabled} />
    <button class="rounded border border-line px-2 py-1 text-xs" onclick={add} disabled={disabled || !draft.key || !!draftWhenError || !!argsError}>追加</button>
  </div>
  {#if draftWhenError || argsError}<p class="mt-1 text-[11px] text-err">{draftWhenError ?? argsError}</p>{/if}
</section>
