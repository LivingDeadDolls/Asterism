import { getContext, setContext } from 'svelte';
import type { EditableLayer } from '../../domain/config/snapshot';
import type { RepoRef } from '../../domain/task';

/** 設定の行が、画面全体から受け取るもの（入れ子の欄まで props で渡さずに済むように）。 */
export interface RowContext {
  /** 書き込む階層（グローバルの画面なら global、プロジェクトの設定なら repo） */
  layer: EditableLayer;
  /** その項目をリポジトリの階層で上書きしているプロジェクト（グローバルの画面だけ。ほかは空） */
  overridesOf(path: string): RepoRef[];
  /** そのプロジェクトの設定へ移る */
  openProject(repo: RepoRef): void;
}

const KEY = Symbol('settings-row');
export const provideRowContext = (c: RowContext) => setContext(KEY, c);
export const useRowContext = () => getContext<RowContext | undefined>(KEY);
