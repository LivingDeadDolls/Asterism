import type { ResolvedConfig } from '../domain/config/snapshot';
import { themeColors, type ThemeFile } from '../domain/theme';
import { translucencyVars } from '../domain/translucency';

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
  const glass = translucencyVars(a.translucency);
  if (glass) root.dataset.translucent = '';
  else delete root.dataset.translucent;
  for (const [name, value] of Object.entries(glass ?? {})) root.style.setProperty(name, value);
}

/** 半透明の後ろに敷く画像（Blob の URL）。null なら外す。ウィンドウ全体に、縦横比を保ってすき間なく敷く（app.css の #asterism-backdrop） */
export function applyBackdrop(url: string | null, doc = document) {
  const id = 'asterism-backdrop';
  let el = doc.getElementById(id);
  if (url === null) return el?.remove();
  if (!el) {
    el = doc.createElement('div');
    el.id = id;
    el.setAttribute('aria-hidden', 'true');
    doc.body.prepend(el);
  }
  el.style.backgroundImage = `url("${url}")`;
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
