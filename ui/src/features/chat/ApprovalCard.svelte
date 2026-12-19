<script lang="ts">
  import { useApp } from '../../app/context';
  import { ACTION_LABELS, describeReason } from '../../domain/approval';
  import { toolKindLabel } from '../../domain/tool-kind';
  import Icon from '../../components/icons/Icon.svelte';
  import type { SessionEvent } from '../../domain/session-event';

  let { event, taskId }: { event: Extract<SessionEvent, { type: 'permission' }>; taskId: string } = $props();
  const { commands } = useApp();

  const subject = $derived(event.request.command ?? event.request.paths.join(', '));
  const pending = $derived(!event.outcome);
</script>

<div
  class="rounded-md border px-3 py-2 {pending ? 'border-warn bg-warn/10' : 'border-line'}"
  role={pending ? 'alert' : undefined}
  data-approval={pending ? taskId : undefined}
>
  <div class="flex items-center gap-2">
    <span class="flex items-center gap-1 text-xs font-semibold {pending ? 'text-warn' : 'text-muted'}">
      {#if pending}<Icon name="warning" size={13} />{/if}
      {pending ? '承認待ち' : event.outcome === 'allowed' ? '✓ 許可' : '✗ 拒否'}
    </span>
    <span class="text-xs text-muted">{toolKindLabel(event.request.kind)}</span>
    <code class="min-w-0 flex-1 truncate font-mono text-xs">{subject}</code>
  </div>
  {#if event.decision}
    <div class="mt-1 text-xs text-muted">
      判定: {ACTION_LABELS[event.decision.action] ?? event.decision.action}（{describeReason(event.decision.reason)}）{event.by === 'auto' ? ' → 自動で回答' : ''}
    </div>
  {/if}
  {#if pending}
    <div class="mt-2 flex gap-2">
      <button class="rounded bg-accent px-3 py-1 text-xs font-semibold text-bg" onclick={() => commands.run('approval.allow', { session: taskId, request: event.id })}>許可 ⌘⏎</button>
      <button class="rounded border border-line px-3 py-1 text-xs" onclick={() => commands.run('approval.deny', { session: taskId, request: event.id })}>拒否 ⌘⌫</button>
    </div>
  {/if}
</div>
