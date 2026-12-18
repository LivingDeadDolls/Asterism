import type { ThemeFile } from '../domain/theme';

/** 配色テーマのファイル（`themes/*.toml`）とユーザー CSS（`appearance.custom_css`）を読む。 */
export interface ThemePort {
  list(): Promise<ThemeFile[]>;
  /** ユーザー CSS の中身。.css でない・読めないときは null */
  customCss(path: string): Promise<string | null>;
}
