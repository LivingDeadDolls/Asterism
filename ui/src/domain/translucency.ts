import type { ResolvedConfig } from './config/snapshot';

export type Translucency = ResolvedConfig['appearance']['translucency'];

/** 背景画像に選べる拡張子（中身の検査は Rust の asterism-adapter-config-fs::backgrounds） */
export const BACKGROUND_EXTENSIONS = ['png', 'jpg', 'jpeg', 'webp', 'gif'] as const;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, Number.isFinite(v) ? v : lo));

/**
 * 半透明のときに画面に当てる CSS 変数（app.css の `:root[data-translucent]` が使う）。オフなら null。
 * `--a-glass` は面の色をどれだけ残すか（color-mix の割合）。範囲の外の値は端に丸める
 */
export function translucencyVars(t: Translucency): Record<string, string> | null {
  if (!t.enabled) return null;
  return {
    '--a-glass': `${Math.round(clamp(t.opacity, 0, 1) * 100)}%`,
    '--a-backdrop-opacity': String(clamp(t.image_opacity, 0, 1)),
    '--a-backdrop-blur': `${clamp(t.image_blur, 0, 40)}px`,
  };
}

/** 画面に敷く背景画像の名前。半透明がオフなら使わない */
export const backdropImage = (t: Translucency) => (t.enabled && t.image ? t.image : null);

/** 背景画像の名前（拡張子）から MIME。知らない拡張子は空（ブラウザが中身から決める） */
export function backgroundMime(name: string): string {
  const ext = name.slice(name.lastIndexOf('.') + 1).toLowerCase();
  return { png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', webp: 'image/webp', gif: 'image/gif' }[ext] ?? '';
}
