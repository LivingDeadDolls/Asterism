import type { DockviewApi } from 'dockview-core';

/**
 * 表示中のタブが変わったら、タブの並びをスクロールしてそのタブを見える位置に出す
 * （タブ数のボタンの一覧から、並びに入りきっていないタブを選んだときなど）。
 */
export function keepActiveTabVisible(dock: DockviewApi): { dispose(): void } {
  return dock.onDidActivePanelChange(({ panel }) => {
    if (!panel) return;
    // タブの見た目が切り替わってから測る
    requestAnimationFrame(() => {
      panel.group.element.querySelector('.dv-tab.dv-active-tab')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    });
  });
}
