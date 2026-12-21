<script lang="ts">
  import { tick } from 'svelte';
  import { onScreen } from '../../app/approval-visible';
  import { useApp } from '../../app/context';
  import { ACTION_LABELS, describeReason } from '../../domain/approval';
  import { toolKindLabel } from '../../domain/tool-kind';
  import Icon from '../../components/icons/Icon.svelte';
  import type { SessionEvent } from '../../domain/session-event';

  /** keyed: ⌘⏎・⌘⌫ で答えるカード（いちばん古い承認待ち）。ショートカットの表示もこのカードだけ */
  let { event, taskId, keyed }: { event: Extract<SessionEvent, { type: 'permission' }>; taskId: string; keyed: boolean } = $props();
  const { commands } = useApp();

  const subject = $derived(event.request.command ?? event.request.paths.join(', '));
  const pending = $derived(!event.outcome);

  let card: HTMLDivElement;
  let allow = $state<HTMLButtonElement>();
  const composerOf = () => card.closest('[data-chat]')?.querySelector<HTMLTextAreaElement>('textarea[data-composer]');

  // カードが出たら「許可」にフォーカスを移す。操作中の場所が同じ Chat パネルの中の、文字を打つ欄以外にあるときだけ
  // （ほかの場所での作業のキーを奪わない）。body は数えない（when の approvalChatFocus と同じ）
  // 入力欄は空でも移さない: 次の指示を打ち始めた「ok 」や変換の Space・Enter で許可になるため（入力欄からは ⌘⏎・⌘⌫ で答えられる）
  // 画面の外（履歴をさかのぼって読んでいる）のカードには移さない（見えないボタンを Enter・Space で押せてしまう）。Timeline が一番下へ追従してから見る
  $effect(() => {
    if (!pending || !allow) return;
    const take = () => {
      const active = document.activeElement;
      const typing = active instanceof HTMLTextAreaElement || active instanceof HTMLInputElement || (active instanceof HTMLElement && active.isContentEditable);
      if (active && active !== document.body && !typing && card.closest('[data-chat]')?.contains(active) && onScreen(card)) allow?.focus({ preventScroll: true });
    };
    let frame = requestAnimationFrame(() => (frame = requestAnimationFrame(take)));
    return () => cancelAnimationFrame(frame);
  });
  // カードの中にフォーカスがあるまま答えたら、ボタンが消える前に入力欄へ戻す（body に落ちると Chat パネルの外とみなされ、⌘⏎・⌘⌫ が効かない）
  $effect.pre(() => {
    if (pending || !card?.contains(document.activeElement)) return;
    const composer = composerOf();
    void tick().then(() => composer?.focus({ preventScroll: true }));
  });

  // 押しっぱなしのキーのリピートでは、フォーカスが移ってきたボタンを押させない（押し直したときだけ押せる）。Space は離したときに押される。
  // フォーカスしたあとに履歴をさかのぼってカードが画面の外に出たら、キーでは押させない（見えないボタンを Enter・Space で押せてしまう）
  let spaceOn: EventTarget | null = null;
  function guardDown(e: KeyboardEvent) {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    if (e.key === ' ' && !e.repeat) spaceOn = e.currentTarget;
    if (e.repeat || !onScreen(card)) e.preventDefault();
  }
  function guardUp(e: KeyboardEvent) {
    if (e.key !== ' ') return;
    if (spaceOn !== e.currentTarget || !onScreen(card)) e.preventDefault();
    spaceOn = null;
  }
</script>

<div
  bind:this={card}
  class="rounded-md border px-3 py-2 {pending ? 'border-warn bg-warn/10' : 'border-line'}"
  role={pending ? 'alert' : undefined}
  data-approval={pending && keyed ? taskId : undefined}
  data-request={event.id}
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
      <button
        bind:this={allow}
        class="rounded bg-accent px-3 py-1 text-xs font-semibold text-bg"
        onkeydown={guardDown}
        onkeyup={guardUp}
        onclick={() => commands.run('approval.allow', { session: taskId, request: event.id })}>許可{keyed ? ' ⌘⏎' : ''}</button
      >
      <button
        class="rounded border border-line px-3 py-1 text-xs"
        onkeydown={guardDown}
        onkeyup={guardUp}
        onclick={() => commands.run('approval.deny', { session: taskId, request: event.id })}>拒否{keyed ? ' ⌘⌫' : ''}</button
      >
    </div>
  {/if}
</div>
