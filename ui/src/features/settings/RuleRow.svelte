<script lang="ts">
  import type { ApprovalRule } from '../../domain/config/types.gen';

  let {
    rule,
    editable,
    lockable,
    onChange,
    onRemove,
  }: { rule: ApprovalRule; editable: boolean; lockable: boolean; onChange: (r: ApprovalRule) => void; onRemove: () => void } = $props();

  const KINDS = ['', 'read', 'edit', 'delete', 'move', 'search', 'execute', 'think', 'fetch', 'other'];
  const input = 'rounded border border-line bg-bg px-1.5 py-0.5 text-xs disabled:border-transparent disabled:bg-transparent';
  const patch = (p: Partial<ApprovalRule>) => onChange({ ...rule, ...p });
  const opt = (v: string) => (v.trim() === '' ? undefined : v.trim());
</script>

<tr class="border-b border-line/60">
  <td><input class="{input} w-16" disabled={!editable} value={rule.agent ?? '*'} onchange={(e) => patch({ agent: e.currentTarget.value || '*' })} /></td>
  <td>
    <select class={input} disabled={!editable} value={rule.kind ?? ''} onchange={(e) => patch({ kind: opt(e.currentTarget.value) })}>
      {#each KINDS as k (k)}<option value={k}>{k || '（全種類）'}</option>{/each}
    </select>
  </td>
  <td><input class="{input} w-full font-mono" disabled={!editable} value={rule.command ?? ''} onchange={(e) => patch({ command: opt(e.currentTarget.value) })} /></td>
  <td>
    <input class="{input} w-full font-mono" disabled={!editable} value={(rule.paths ?? []).join(', ')}
      onchange={(e) => patch({ paths: e.currentTarget.value.split(',').map((p) => p.trim()).filter(Boolean) })} />
  </td>
  <td>
    <select class="{input} {rule.action === 'allow' ? 'text-ok' : rule.action === 'deny' ? 'text-err' : 'text-warn'}" disabled={!editable}
      value={rule.action} onchange={(e) => patch({ action: e.currentTarget.value as ApprovalRule['action'] })}>
      <option value="allow">allow</option><option value="deny">deny</option><option value="ask">ask</option>
    </select>
  </td>
  <td class="text-center">
    {#if lockable}
      <input type="checkbox" class="accent-accent" disabled={!editable} checked={!!rule.locked} onchange={(e) => patch({ locked: e.currentTarget.checked })} />
    {:else if rule.locked}🔒{/if}
  </td>
  <td>{#if editable}<button class="text-xs text-err" onclick={onRemove} aria-label="削除">✕</button>{/if}</td>
</tr>
