import { moveItem } from '../../domain/reorder';

/** 右パネルで切り替える表示。 */
export type RightView = 'explorer' | 'scm' | 'sidechat' | 'subagents';

/** 画面の開閉状態や並び順（保存はしない）。 */
export class UiStore {
  leftOpen = $state(true);
  rightOpen = $state(true);
  rightView = $state<RightView>('explorer');
  settingsOpen = $state(false);
  /** サイドバーでのプロジェクトの並び（リポジトリ名）。ここにないものは後ろに付く */
  repoOrder = $state<string[]>([]);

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
