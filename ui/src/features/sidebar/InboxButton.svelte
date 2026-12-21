<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import { ago } from '../../domain/agent-history';
  import { INBOX_LABEL, type InboxItem } from '../../domain/inbox';

  /**
   * 受信箱（サイドバーの上）: 承認待ち・作業の完了・失敗・実行しなかった定期実行の一覧。未読の数を出す。
   * 押すとそのタスクに移り、既読にする。コマンド inbox.open でも開く（既定のキーは付けない）。
   */
  /** 一覧を出す位置（窓の左端から。サイドバーを閉じたときの縦の列からは、列の右に出す） */
  let { at = 'left-2' }: { at?: string } = $props();
  const { inbox, tasks, commands, ui, ports } = useApp();

  const tone: Record<InboxItem['kind'], string> = { approval: 'bg-warn', done: 'bg-ok', error: 'bg-err', missed: 'bg-muted', crash: 'bg-err' };
  // 定期実行の知らせ・クラッシュなど、タスクに結び付かないものは出どころだけを出す
  const titleOf = (item: InboxItem) => (item.task ? (tasks.byId(item.task)?.title ?? item.task) : item.kind === 'crash' ? 'Asterism' : '定期実行');

  function open(item: InboxItem) {
    inbox.markRead(item.id);
    ui.inboxOpen = false;
    if (item.kind === 'crash') void ports.desktop.openCrashes().catch((e) => (ui.notice = `クラッシュレポートのフォルダを開けません: ${e}`));
    else if (item.task) commands.run('task.focus', { task: item.task });
  }

  $effect(() => {
    if (!ui.inboxOpen) return;
    const close = (e: Event) => {
      if (e instanceof KeyboardEvent ? e.key === 'Escape' : !(e.target as HTMLElement).closest('[data-inbox]')) ui.inboxOpen = false;
    };
    // 開いた押下そのものの後に付ける
    const timer = setTimeout(() => {
      window.addEventListener('click', close);
      window.addEventListener('keydown', close);
    });
    return () => {
      clearTimeout(timer);
      window.removeEventListener('click', close);
      window.removeEventListener('keydown', close);
    };
  });
</script>

<div class="relative" data-inbox>
  <button
    class="relative rounded p-1 text-muted hover:bg-raised hover:text-fg"
    aria-label={inbox.unread ? `受信箱（未読 ${inbox.unread} 件）` : '受信箱'}
    title="受信箱"
    aria-expanded={ui.inboxOpen}
    onclick={() => (ui.inboxOpen = !ui.inboxOpen)}
  >
    <Icon name="bell" />
    {#if inbox.unread}
      <span class="absolute -top-0.5 -right-0.5 grid h-3.5 min-w-3.5 place-items-center rounded-full bg-accent px-0.5 text-[9px] leading-none font-semibold text-bg">{inbox.unread > 99 ? '99+' : inbox.unread}</span>
    {/if}
  </button>
  {#if ui.inboxOpen}
    <!-- サイドバーの幅より広いので、窓の左端から出す（サイドバーはいつも左端にある） -->
    <div class="fixed top-[38px] {at} z-50 flex max-h-[60vh] w-80 flex-col rounded-md border border-line bg-panel text-xs shadow-xl" role="dialog" aria-label="受信箱">
      <div class="flex items-center gap-2 border-b border-line px-3 py-2">
        <span class="flex-1 font-semibold">受信箱</span>
        <button class="text-muted hover:text-fg disabled:opacity-40" disabled={!inbox.unread} onclick={() => inbox.markAllRead()}>すべて既読にする</button>
        <button class="text-muted hover:text-fg disabled:opacity-40" disabled={!inbox.items.length} onclick={() => inbox.clear()}>すべてクリア</button>
      </div>
      <div class="min-h-0 overflow-y-auto">
        {#each inbox.items as item (item.id)}
          <button class="flex w-full items-start gap-2 border-b border-line/60 px-3 py-2 text-left hover:bg-raised/60" onclick={() => open(item)}>
            <span class="mt-1 size-2 shrink-0 rounded-full {item.read ? 'bg-transparent' : tone[item.kind]}" aria-hidden="true"></span>
            <span class="min-w-0 flex-1">
              <span class="block truncate {item.read ? 'text-muted' : 'font-semibold'}">{titleOf(item)}</span>
              <span class="block truncate text-muted">{INBOX_LABEL[item.kind]}{item.detail ? `: ${item.detail}` : ''}</span>
            </span>
            <span class="shrink-0 text-[10px] text-muted">{ago(item.at)}</span>
          </button>
        {:else}
          <div class="px-3 py-3 text-muted">対応が必要なものはありません</div>
        {/each}
      </div>
    </div>
  {/if}
</div>
