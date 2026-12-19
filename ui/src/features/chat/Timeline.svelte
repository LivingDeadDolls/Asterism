<script lang="ts">
  import { useApp } from '../../app/context';
  import type { Session } from '../../app/stores/session.svelte';
  import Icon from '../../components/icons/Icon.svelte';
  import ApprovalCard from './ApprovalCard.svelte';
  import ThoughtBlock from './ThoughtBlock.svelte';
  import ToolCallCard from './ToolCallCard.svelte';

  let { session, taskId }: { session: Session; taskId: string } = $props();
  const { config } = useApp();

  const timeline = $derived(config.snapshot?.config.timeline);
  // ⌘⏎・⌘⌫ で答えるのは、いちばん古い承認待ちのカードだけ（見えているときに限る。app/approval-visible.ts）
  const keyed = $derived(session.events.find((e) => e.type === 'permission' && !e.outcome)?.id);
  let scroller: HTMLDivElement;
  let stick = true;

  // 一番下にいるときだけ追従する。上を読んでいるときは動かさない
  const onScroll = () => {
    stick = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 40;
  };
  $effect(() => {
    const last = session.events.at(-1);
    void (last && 'text' in last && last.text); // ストリームで伸びる本文にも追従する
    if (stick) requestAnimationFrame(() => scroller?.scrollTo({ top: scroller.scrollHeight }));
  });
</script>

<div bind:this={scroller} onscroll={onScroll} class="flex-1 overflow-y-auto px-4 py-3" data-chat-scroll>
  <div class="mx-auto flex flex-col gap-2.5" style:max-width={timeline?.max_width ? `${timeline.max_width}px` : 'none'}>
    {#if session.trimmed}
      <div class="text-center text-xs text-muted">古いイベント {session.trimmed} 件を省略しました（timeline.max_events_in_memory）</div>
    {/if}
    {#each session.events as ev (ev.id)}
      {#if ev.type === 'user'}
        <div class="self-end rounded-lg bg-raised px-3 py-2 whitespace-pre-wrap">{ev.text}</div>
      {:else if ev.type === 'message'}
        <div class="leading-relaxed whitespace-pre-wrap">{ev.text}</div>
      {:else if ev.type === 'thought' && timeline?.thoughts !== 'hidden'}
        <ThoughtBlock text={ev.text} expanded={timeline?.thoughts === 'expanded'} />
      {:else if ev.type === 'tool'}
        <ToolCallCard event={ev} detailed={timeline?.tool_calls === 'detailed'} />
      {:else if ev.type === 'permission'}
        <ApprovalCard event={ev} {taskId} keyed={ev.id === keyed} />
      {:else if ev.type === 'turn_end'}
        <div class="text-center text-xs text-muted">― 応答完了 ―</div>
      {:else if ev.type === 'error'}
        <div class="flex items-start gap-1.5 rounded-md border border-err/50 px-3 py-2 text-err"><Icon name="warning" size={14} />{ev.text}</div>
      {:else if ev.type === 'notice'}
        <div class="flex items-start gap-1.5 rounded-md border border-warn/50 px-3 py-2 text-warn"><Icon name="warning" size={14} />{ev.text}</div>
      {/if}
    {/each}
  </div>
</div>
