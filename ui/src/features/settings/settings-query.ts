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

/** 項目の名前と説明（下の項目も含む）。 */
function words(schema: Schema, root: Schema, key: string, depth = 0): string[] {
  const s = deref(schema, root);
  const out = [key, s.description ?? schema.description ?? ''];
  if (depth < 3) for (const [k, sub] of Object.entries(s.properties ?? {})) out.push(...words(sub, root, k, depth + 1));
  return out;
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

/** 分類の中で出す項目の判定。分類の名前・説明に文字が含まれるときは、文字の条件はそれで満たす（分類の項目を全部出す）。 */
export function fieldFilter(root: Schema, category: string, q: SettingsQuery, provenance: Record<string, Layer>): (key: string) => boolean {
  const cat = deref(root.properties?.[category], root);
  const catHay = `${category}\n${cat.description ?? ''}`.toLowerCase();
  const textInCategory = !!q.text && q.text.split(' ').every((w) => catHay.includes(w));
  const rest = textInCategory ? { ...q, text: '' } : q;
  return (key) => fieldMatches(root, category, key, rest, provenance);
}

/** プロジェクトの分類に一緒に出す worktree の項目（タスク作成の初期値。値の置き場所は worktree のまま） */
export const PROJECT_WORKTREE_KEYS = ['root', 'name_template', 'branch_template', 'base_ref', 'setup', 'teardown'];

/** 分類に出す項目が 1 つでもあるか。 */
export function categoryHasMatch(root: Schema, category: string, q: SettingsQuery, provenance: Record<string, Layer>): boolean {
  const keys = Object.keys(deref(root.properties?.[category], root).properties ?? {});
  if (category === 'project' && PROJECT_WORKTREE_KEYS.some(fieldFilter(root, 'worktree', q, provenance))) return true;
  return keys.some(fieldFilter(root, category, q, provenance));
}
