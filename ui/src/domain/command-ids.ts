/** キーバインドに書けるコマンド。`*.N` / `*.<名前>` は末尾が引数になる。 */
export const COMMANDS: { id: string; label: string }[] = [
  { id: 'panel.openChat', label: 'Chat タブを開く' },
  { id: 'panel.openDiff', label: 'Diff タブを開く' },
  { id: 'panel.openTerminal', label: 'Terminal タブを開く' },
  { id: 'panel.openBoard', label: 'Board タブを開く' },
  { id: 'panel.openSettings', label: '設定タブを開く' },
  { id: 'layout.reset', label: 'レイアウトを初期配置に戻す' },
  { id: 'layout.apply.<名前>', label: 'layout.presets の配置にする' },
  { id: 'task.focus.<N>', label: 'N 番目のタスクを開く' },
  { id: 'approval.allow', label: '承認待ちを許可' },
  { id: 'approval.deny', label: '承認待ちを拒否' },
  { id: '-', label: '割り当てを外す' },
];
