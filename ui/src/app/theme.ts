import type { ResolvedConfig } from '../domain/config/snapshot';
import { themeColors, type ThemeFile } from '../domain/theme';

/** 前に当てた CSS 変数（テーマを替えたとき、新しい配色に無いものを外すため） */
let applied = new Set<string>();

/** appearance の設定と配色テーマを、CSS 変数と data 属性に反映する。 */
export function applyAppearance(a: ResolvedConfig['appearance'], themes: ThemeFile[] = [], root = document.documentElement) {
  const { mode, colors } = themeColors(a, themes, matchMedia('(prefers-color-scheme: dark)').matches);
  root.dataset.theme = mode;
  root.dataset.density = a.density;
  root.dataset.fileIcons = a.file_icons;
  root.style.setProperty('--a-accent', a.accent);
  root.style.setProperty('--a-font-ui', a.font_ui);
  root.style.setProperty('--a-font-mono', a.font_mono);
  root.style.setProperty('--a-font-size', `${a.font_size}px`);
  root.style.zoom = String(a.ui_zoom);
  for (const name of applied) if (!(name in colors)) root.style.removeProperty(name);
  for (const [name, value] of Object.entries(colors)) root.style.setProperty(name, value);
  applied = new Set(Object.keys(colors));
}

/** ユーザー CSS（appearance.custom_css の中身）を、画面の最後の <style> として入れる。null なら外す。 */
export function applyCustomCss(css: string | null, doc = document) {
  const id = 'asterism-custom-css';
  let el = doc.getElementById(id) as HTMLStyleElement | null;
  if (css === null) return el?.remove();
  if (!el) {
    el = doc.createElement('style');
    el.id = id;
    doc.head.append(el);
  }
  el.textContent = css;
}
