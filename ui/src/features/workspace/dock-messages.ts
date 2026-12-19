/** dockview が読み上げる文（既定は英語）。dockview-core の DockviewMessages と同じ形 */
const SIDE: Record<string, string> = { top: '上', bottom: '下', left: '左', right: '右' };
const where = (position: string, target: string) => (position === 'center' ? `${target} のタブ` : `${target} の${SIDE[position] ?? position}に分割`);

export const DOCK_MESSAGES = {
  panelOpened: (title: string) => `${title} を開きました`,
  panelClosed: (title: string) => `${title} を閉じました`,
  groupMaximized: (title: string) => `${title} を最大化しました`,
  groupRestored: (title: string) => `${title} を元のサイズに戻しました`,
  groupFloated: (title: string) => `${title} をフローティングにしました`,
  groupDocked: (title: string) => `${title} をドッキングしました`,
  groupPoppedOut: (title: string) => `${title} を新しいウィンドウで開きました`,
  closeTab: (title: string) => `${title} を閉じる`,
  closeTabPlain: () => '閉じる',
  movePickTarget: (source: string, target: string, current: number, total: number) =>
    `${source} を移動中。移動先は ${target}（${current}/${total}）。Enter で位置を選択、Esc でキャンセルします。`,
  movePickEdge: (position: string, target: string) => `${where(position, target)}。矢印キーで変更、Enter で確定、Esc で戻ります。`,
  moveCommitted: (source: string, target: string, position: string) => `${source} を${where(position, target)}へ移動しました。`,
  moveCancelled: () => '移動をキャンセルしました。',
  moveNotAllowed: () => 'この位置には移動できません。',
  moveFloated: (source: string) => `${source} をフローティングにしました。`,
};
