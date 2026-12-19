<script lang="ts">
  import Icon from '../../components/icons/Icon.svelte';
  import Switch from '../../components/Switch.svelte';
  import type { Layer } from '../../domain/config/snapshot';
  import type { ApprovalRule } from '../../domain/config/types.gen';
  import LayerBadge from './LayerBadge.svelte';

  let {
    rule,
    from,
    editable,
    lockable,
    onChange,
    onRemove,
  }: {
    rule: ApprovalRule;
    /** この画面とは別の階層の行なら、その階層（札を出す） */
    from?: Layer;
    editable: boolean;
    lockable: boolean;
    onChange: (r: ApprovalRule) => void;
    onRemove: () => void;
  } = $props();

  // ACP の tool kind（値はそのまま書く。名前は画面だけ）
  const KINDS: [string, string][] = [
    ['', '（すべて）'], ['read', '読み取り'], ['edit', '編集'], ['delete', '削除'], ['move', '移動'], ['search', '検索'],
    ['execute', '実行'], ['think', '思考'], ['fetch', '取得'], ['other', 'その他'],
  ];
  const input = 'rounded-md border border-line bg-bg px-1.5 py-0.5 text-xs disabled:border-transparent disabled:bg-transparent';
  const patch = (p: Partial<ApprovalRule>) => onChange({ ...rule, ...p });
  const opt = (v: string) => (v.trim() === '' ? undefined : v.trim());
</script>

<tr class="group/rule border-t border-line/60">
  <td class="px-1 py-1"><input class="{input} w-20" aria-label="エージェント" disabled={!editable} value={rule.agent ?? '*'} onchange={(e) => patch({ agent: e.currentTarget.value || '*' })} /></td>
  <td class="px-1">
    <select class={input} aria-label="種類" disabled={!editable} value={rule.kind ?? ''} onchange={(e) => patch({ kind: opt(e.currentTarget.value) })}>
      {#each KINDS as [k, label] (k)}<option value={k}>{label}</option>{/each}
    </select>
  </td>
  <td class="px-1"><input class="{input} w-full font-mono" aria-label="コマンド" disabled={!editable} value={rule.command ?? ''} onchange={(e) => patch({ command: opt(e.currentTarget.value) })} /></td>
  <td class="px-1">
    <input class="{input} w-full font-mono" aria-label="パス（カンマ区切り）" disabled={!editable} value={(rule.paths ?? []).join(', ')}
      onchange={(e) => patch({ paths: e.currentTarget.value.split(',').map((p) => p.trim()).filter(Boolean) })} />
  </td>
  <td class="px-1">
    <select class="{input} {rule.action === 'allow' ? 'text-ok' : rule.action === 'deny' ? 'text-err' : 'text-warn'}" aria-label="動作" disabled={!editable}
      value={rule.action} onchange={(e) => patch({ action: e.currentTarget.value as ApprovalRule['action'] })}>
      <option value="allow">許可</option><option value="deny">拒否</option><option value="ask">確認</option>
    </select>
  </td>
  <td class="px-1 text-center">
    {#if lockable}
      <span class="inline-flex"><Switch checked={!!rule.locked} disabled={!editable} label="固定" onchange={(v) => patch({ locked: v })} /></span>
    {:else if rule.locked}🔒{/if}
  </td>
  <td class="w-8 px-1 text-right">
    {#if editable}
      <button class="grid size-6 place-items-center rounded text-muted opacity-0 group-hover/rule:opacity-100 group-focus-within/rule:opacity-100 hover:text-err focus-visible:opacity-100"
        onclick={onRemove} aria-label="ルールを削除" title="ルールを削除"><Icon name="trash" size={14} /></button>
    {:else if from}<LayerBadge layer={from} />{/if}
  </td>
</tr>
