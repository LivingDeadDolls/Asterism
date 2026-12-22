<script lang="ts">
  import { useApp } from '../../app/context';
  import ProviderLogo from '../../components/icons/ProviderLogo.svelte';
  import type { Task } from '../../domain/task';
  import { APPROVAL_MODE_LABELS } from '../../domain/approval';

  /** onCancel はエージェントが応答中のときだけ渡す（「止める」を出す） */
  let { task, onSend, onCancel = null }: { task: Task; onSend: (text: string) => void; onCancel?: (() => void) | null } = $props();
  const { config } = useApp();

  let text = $state('');
  const agent = $derived(config.snapshot?.config.agents.profiles[task.agent]);
  const mode = $derived(config.snapshot?.config.approval.mode);

  function submit(e: KeyboardEvent) {
    // IME の変換確定の Enter では送らない（WebKit は確定のキーを isComposing なし・keyCode 229 で送ることがある）
    // キー割り当てが先に使ったキー（空の入力欄での ⌘⏎ の承認など）では送らない（⌘⏎ は、文字があれば送信になる）
    if (e.key !== 'Enter' || e.shiftKey || e.isComposing || e.keyCode === 229 || e.defaultPrevented || !text.trim()) return;
    e.preventDefault();
    onSend(text.trim());
    text = '';
  }
</script>

<div class="border-t border-line p-3">
  <div class="rounded-lg border border-line bg-bg focus-within:border-accent">
    <textarea
      class="block w-full resize-none bg-transparent px-3 py-2 outline-none"
      rows="2"
      data-composer
      placeholder="メッセージを入力（Enter で送信、Shift+Enter で改行）"
      bind:value={text}
      onkeydown={submit}
    ></textarea>
    <div class="flex gap-2 px-3 pb-2 text-[11px] text-muted">
      <span class="flex items-center gap-1 rounded-full border border-line px-2" title="プロバイダー: {agent?.provider ?? '不明'}">
        <ProviderLogo provider={agent?.provider} size={12} />{agent?.label || task.agent}
      </span>
      {#if agent?.default_model}<span class="rounded-full border border-line px-2">{agent.default_model}</span>{/if}
      {#if mode}<span class="rounded-full border border-line px-2" title="承認の方法">{APPROVAL_MODE_LABELS[mode]}</span>{/if}
      {#if onCancel}
        <button class="ml-auto rounded-full border border-err/60 px-2 text-err hover:bg-err/10" title="エージェントの応答を停止" onclick={onCancel}>停止</button>
      {/if}
    </div>
  </div>
</div>
