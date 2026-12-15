import { moveItem } from '../../domain/reorder';

/** 右パネルで切り替える表示。 */
export type RightView = 'explorer' | 'scm' | 'sidechat' | 'subagents';

/** タスクを開いた直後に、そのタスクのタブとして開くターミナル（「ターミナルで起動」）。 */
export interface PendingTerminal {
  taskId: string;
  command: string;
}

/** 画面の開閉状態や並び順（保存はしない）。 */
export class UiStore {
  /** 1 つのタスク専用の別ウィンドウか（サイドバーを出さない） */
  taskWindow = false;
  leftOpen = $state(true);
  readonly defaultLeftWidth = 260;
  /** サイドバーの幅（px）。境目のドラッグで変える */
  leftWidth = $state(this.defaultLeftWidth);
  rightOpen = $state(true);
  rightView = $state<RightView>('explorer');
  settingsOpen = $state(false);
  /** 開いているパレット（コマンド ⌘⇧P / タスクの切り替え ⌘P） */
  palette = $state<'commands' | 'tasks' | null>(null);
  /** 設定を開いたときに最初に出すカテゴリ（null なら前回のまま） */
  settingsCategory = $state<string | null>(null);
  pendingTerminal = $state<PendingTerminal | null>(null);
  /** 開いているターミナルのタブ（パネル ID）ごとの「何かが動いている途中か」。タブを閉じる前の確認に使う */
  readonly terminalBusy = new Map<string, () => boolean>();
  /** サイドバーでのプロジェクトの並び（リポジトリ名）。ここにないものは後ろに付く */
  repoOrder = $state<string[]>([]);

  setLeftWidth(px: number) {
    this.leftWidth = Math.round(Math.min(480, Math.max(180, px)));
  }

  openSettings(category: string | null = null) {
    this.settingsCategory = category;
    this.settingsOpen = true;
  }

  sortRepos<T>(groups: [string, T][]): [string, T][] {
    const rank = (name: string) => {
      const i = this.repoOrder.indexOf(name);
      return i === -1 ? Infinity : i;
    };
    return [...groups].sort((a, b) => rank(a[0]) - rank(b[0]));
  }

  /** ドラッグでの並び替え。`shown` は今の表示順。 */
  moveRepo(shown: string[], from: string, to: string) {
    this.repoOrder = moveItem(shown, from, to);
  }
}
