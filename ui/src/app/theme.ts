import type { ResolvedConfig } from '../domain/config/snapshot';

/** appearance の設定を CSS 変数と data 属性に反映する。 */
export function applyAppearance(a: ResolvedConfig['appearance'], root = document.documentElement) {
  const dark = a.theme === 'dark' || (a.theme === 'system' && matchMedia('(prefers-color-scheme: dark)').matches);
  root.dataset.theme = dark ? 'dark' : 'light';
  root.dataset.density = a.density;
  root.style.setProperty('--a-accent', a.accent);
  root.style.setProperty('--a-font-ui', a.font_ui);
  root.style.setProperty('--a-font-mono', a.font_mono);
  root.style.setProperty('--a-font-size', `${a.font_size}px`);
  root.style.zoom = String(a.ui_zoom);
  for (const [name, value] of Object.entries(a.colors)) {
    if (name.startsWith('--')) root.style.setProperty(name, value);
  }
}
