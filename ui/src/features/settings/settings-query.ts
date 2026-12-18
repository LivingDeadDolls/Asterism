import type { Layer } from '../../domain/config/snapshot.ts';
import { layerOf } from './provenance.ts';
import { deref, type Schema } from './schema.ts';

/** 設定の検索語。`@modified`（既定から変えたもの）と `@layer:<global|repo|task>`（その階層で決めたもの）を、文字の検索と組み合わせられる。 */
export interface SettingsQuery {
  text: string;
  modified: boolean;
  layer: Exclude<Layer, 'default'> | null;
}

const LAYERS = ['global', 'repo', 'task'] as const;

export function parseSettingsQuery(raw: string): SettingsQuery {
  const q: SettingsQuery = { text: '', modified: false, layer: null };
  const words: string[] = [];
  for (const w of raw.trim().split(/\s+/).filter(Boolean)) {
    const layer = /^@layer:(\w+)$/.exec(w)?.[1];
    if (w === '@modified') q.modified = true;
    else if (layer && (LAYERS as readonly string[]).includes(layer)) q.layer = layer as SettingsQuery['layer'];
    else words.push(w.toLowerCase());
  }
  q.text = words.join(' ');
  return q;
}

/** 項目のキー・名前・説明（下の項目も含む）。 */
function words(schema: Schema, root: Schema, key: string, depth = 0): string[] {
  const s = deref(schema, root);
  const out = [key, s.title ?? '', s.description ?? schema.description ?? ''];
  if (depth < 3) for (const [k, sub] of Object.entries(s.properties ?? {})) out.push(...words(sub, root, k, depth + 1));
  return out;
}

/** プロジェクトの分類に一緒に出す worktree の項目（印の付いたもの。タスク作成の初期値。値の置き場所は worktree のまま） */
export function projectWorktreeKeys(root: Schema): string[] {
  return Object.entries(deref(root.properties?.worktree, root).properties ?? {})
    .filter(([, s]) => s['x-project'])
    .map(([k]) => k);
}

/** worktree の項目のうち、印の無いもの（プロジェクトの設定では「ワークツリー」の分類に並ぶもの） */
export function worktreeKeysOutsideProject(root: Schema): string[] {
  const own = projectWorktreeKeys(root);
  return Object.keys(deref(root.properties?.worktree, root).properties ?? {}).filter((k) => !own.includes(k));
}

/**
 * プロジェクトの設定に並べるか: 印（x-project）の付いた項目と、印は無いがそのリポジトリで値を決めている項目（手で書いたものも戻せるように）。
 * 印の付いた worktree の項目はプロジェクトの分類に並べるので、worktree の分類には出さない
 */
export function inProjectSettings(root: Schema, category: string, key: string, provenance: Record<string, Layer>): boolean {
  const marked = !!deref(root.properties?.[category], root).properties?.[key]?.['x-project'];
  if (category === 'worktree' && marked) return false;
  return marked || layerOf(provenance, `${category}.${key}`) === 'repo';
}

/** 分類 `category` の項目 `key` を出すか。文字は名前・説明（下の項目も含む）のどれかに、空白で区切った語がすべて含まれればよい。 */
export function fieldMatches(root: Schema, category: string, key: string, q: SettingsQuery, provenance: Record<string, Layer>): boolean {
  const path = `${category}.${key}`;
  const from = layerOf(provenance, path);
  if (q.modified && from === 'default') return false;
  if (q.layer && !Object.entries(provenance).some(([k, l]) => l === q.layer && (k === path || k.startsWith(`${path}.`) || k.startsWith(`${path}[`)))) return false;
  if (!q.text) return true;
  const sub = deref(root.properties?.[category], root).properties?.[key];
  const hay = (sub ? words(sub, root, key) : [key]).join('\n').toLowerCase();
  return q.text.split(' ').every((w) => hay.includes(w));
}

/**
 * 分類の中で出す項目の判定。分類の名前・説明に文字が含まれるときは、文字の条件はそれで満たす（分類の項目を全部出す）。
 * project はプロジェクトの設定（リポジトリの階層）の画面か。そのときは inProjectSettings の項目だけ
 */
export function fieldFilter(root: Schema, category: string, q: SettingsQuery, provenance: Record<string, Layer>, project = false): (key: string) => boolean {
  const cat = deref(root.properties?.[category], root);
  const catHay = `${category}\n${cat.title ?? ''}\n${cat.description ?? ''}`.toLowerCase();
  const textInCategory = !!q.text && q.text.split(' ').every((w) => catHay.includes(w));
  const rest = textInCategory ? { ...q, text: '' } : q;
  return (key) => (!project || inProjectSettings(root, category, key, provenance)) && fieldMatches(root, category, key, rest, provenance);
}

/** プロジェクトの分類に一緒に出す worktree の項目の判定（印の付いたものだけ） */
export function worktreeFilter(root: Schema, q: SettingsQuery, provenance: Record<string, Layer>): (key: string) => boolean {
  const keys = projectWorktreeKeys(root);
  const show = fieldFilter(root, 'worktree', q, provenance);
  return (key) => keys.includes(key) && show(key);
}

/** 分類に出す項目が 1 つでもあるか。 */
export function categoryHasMatch(root: Schema, category: string, q: SettingsQuery, provenance: Record<string, Layer>, project = false): boolean {
  const keys = Object.keys(deref(root.properties?.[category], root).properties ?? {});
  if (category === 'project' && projectWorktreeKeys(root).some(fieldFilter(root, 'worktree', q, provenance))) return true;
  return keys.some(fieldFilter(root, category, q, provenance, project));
}
