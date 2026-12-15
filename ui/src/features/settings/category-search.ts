import { deref, type Schema } from './schema';

/** カテゴリ名・説明・中の項目名と説明のどれかに検索語を含むか。 */
export function categoryMatches(root: Schema, category: string, query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  const cat = deref(root.properties?.[category], root);
  const words = [category, cat.description ?? ''];
  for (const [key, sub] of Object.entries(cat.properties ?? {})) words.push(key, deref(sub, root).description ?? '');
  return words.join('\n').toLowerCase().includes(q);
}
