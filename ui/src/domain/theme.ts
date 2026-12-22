import type { ResolvedConfig } from './config/snapshot';

/** 配色テーマのファイル（`themes/<id>.toml`）。Rust の asterism_config::theme::ThemeFile と同じ形。 */
export interface ThemeFile {
  id: string;
  label?: string | null;
  mode?: 'system' | 'dark' | 'light' | null;
  colors: Record<string, string>;
}

/** 画面に当てる配色。 */
export interface ThemeColors {
  /** dark / light。テーマが明暗を決めていればそれ、なければ appearance.theme から */
  mode: 'dark' | 'light';
  /** CSS 変数（`--` で始まるものだけ） */
  colors: Record<string, string>;
}

/**
 * 配色を決める。弱い順に「組み込み（CSS）→ テーマの colors → appearance.theme_overrides.<テーマ>.colors → appearance.colors」。
 * 選んだテーマが見つからないときは組み込みの配色のまま（appearance.colors は当てる）。
 */
export function themeColors(a: ResolvedConfig['appearance'], themes: ThemeFile[], systemDark: boolean): ThemeColors {
  const theme = a.color_theme ? themes.find((t) => t.id === a.color_theme) : undefined;
  const mode = theme?.mode && theme.mode !== 'system' ? theme.mode : a.theme;
  const merged = { ...(theme?.colors ?? {}), ...(a.color_theme ? (a.theme_overrides[a.color_theme]?.colors ?? {}) : {}), ...a.colors };
  return {
    mode: mode === 'dark' || (mode === 'system' && systemDark) ? 'dark' : 'light',
    colors: Object.fromEntries(Object.entries(merged).filter(([k]) => k.startsWith('--'))),
  };
}
