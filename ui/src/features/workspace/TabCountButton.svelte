<script lang="ts">
  import type { DockviewGroupPanel, IDockviewPanel } from 'dockview-core';
  import { useApp } from '../../app/context';
  import Menu, { type MenuItem } from '../../components/Menu.svelte';
  import type { PanelParams } from '../../domain/panel';
  import ConfirmCloseTabDialog from './ConfirmCloseTabDialog.svelte';
  import { PANEL_ICONS } from './panel-icons';

  /**
   * タブが入りきらないときに出す、スマホのブラウザのタブボタンのような「角丸の四角に開いているタブの数」。
   * 押すとこのグループのタブの一覧を出す。選ぶとそのタブに切り替わり、行の × で閉じられる（一覧は開いたまま）。
   */
  let { group, count }: { group: DockviewGroupPanel; count: number } = $props();
  const { sessions, ui } = useApp();

  let confirming = $state<{ panel: IDockviewPanel; reason: string; refresh: () => void } | null>(null);

  /** 閉じる前に確認が要る理由（動いている途中なら）。それ以外は null */
  function busyReason(panel: IDockviewPanel): string | null {
    const params = panel.params as PanelParams | undefined;
    if (params?.kind === 'terminal' && ui.terminalBusy.get(panel.id)?.()) {
      return 'このターミナルでは何かが動いている途中です。閉じると止まります。';
    }
    const status = params?.kind === 'chat' ? sessions.get(params.taskId)?.status : undefined;
    if (status === 'running' || status === 'waiting') {
      return 'エージェントが作業している途中です。タブを閉じても作業は止まりませんが、画面からは見えなくなります。';
    }
    return null;
  }

  function close(panel: IDockviewPanel, refresh: () => void) {
    const reason = busyReason(panel);
    if (reason) {
      confirming = { panel, reason, refresh };
      return;
    }
    panel.api.close();
    refresh();
  }

  // 開くたびに今のタブで作る（タブは増減するため）
  const items = (): MenuItem[] =>
    group.panels.map((p) => ({
      label: p.title ?? p.id,
      icon: PANEL_ICONS[(p.params as PanelParams | undefined)?.kind ?? 'chat'],
      checked: p.api.isActive,
      checkedIcon: 'eye',
      run: () => p.api.setActive(),
      trailing: { label: '閉じる', icon: 'close', run: (refresh) => close(p, refresh) },
    }));
</script>

<Menu label="開いているタブ（{count}）" {items} class="ml-1 grid place-items-center rounded p-1 text-muted hover:bg-raised hover:text-fg" placement="below-end">
  {#snippet button()}
    <span class="grid h-4 min-w-4 place-items-center rounded-[4px] border-[1.5px] border-current px-0.5 text-[9px] leading-none font-semibold tabular-nums">{count}</span>
  {/snippet}
</Menu>
{#if confirming}
  {@const c = confirming}
  <ConfirmCloseTabDialog
    title={c.panel.title ?? c.panel.id}
    reason={c.reason}
    onConfirm={() => {
      c.panel.api.close();
      c.refresh();
    }}
    onClose={() => (confirming = null)}
  />
{/if}
