/**
 * 設定の値を、設定ファイルにそのまま貼れる TOML の文字列にする（設定画面の「TOML でコピー」）。
 * 表は `[a.b]` の見出しに、表の配列は `[[a.b]]` に、それより深い表と配列の中の表はインラインテーブルにする。
 * null と undefined のキーは書かない（TOML に null はない）。
 */
export function toTomlText(path: string[], value: unknown): string {
  if (isTable(value)) return table(path, value);
  if (Array.isArray(value) && value.length > 0 && value.every(isTable)) return value.map((v) => table(path, v, true)).join('\n');
  const [last, ...parents] = [...path].reverse();
  const line = `${key(last)} = ${inline(value)}\n`;
  return parents.length ? `[${parents.reverse().map(key).join('.')}]\n${line}` : line;
}

const isTable = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);

function table(path: string[], t: Record<string, unknown>, arrayItem = false): string {
  const head = arrayItem ? `[[${path.map(key).join('.')}]]` : `[${path.map(key).join('.')}]`;
  const lines: string[] = [];
  const later: string[] = [];
  for (const [k, v] of Object.entries(t)) {
    if (v === null || v === undefined) continue;
    // 表の中の表・表の配列は、下に見出しを分けて書く（配列の要素の中ではインラインにする）
    if (!arrayItem && (isTable(v) || (Array.isArray(v) && v.length > 0 && v.every(isTable)))) later.push(toTomlText([...path, k], v));
    else lines.push(`${key(k)} = ${inline(v)}`);
  }
  // 中身が下の表だけの表は、見出しを省く（`[terminal.profiles]` の下に `[terminal.profiles.zsh]` だけがあるとき）
  if (!lines.length && later.length) return later.join('\n');
  return [`${head}\n${lines.map((l) => `${l}\n`).join('')}`, ...later].join('\n');
}

const BARE = /^[A-Za-z0-9_-]+$/;
const key = (k: string) => (BARE.test(k) ? k : JSON.stringify(k));

function inline(v: unknown): string {
  if (typeof v === 'string') return JSON.stringify(v);
  if (typeof v === 'number' || typeof v === 'boolean') return String(v);
  if (Array.isArray(v)) return `[${v.filter((x) => x !== null && x !== undefined).map(inline).join(', ')}]`;
  if (isTable(v)) {
    const parts = Object.entries(v)
      .filter(([, x]) => x !== null && x !== undefined)
      .map(([k, x]) => `${key(k)} = ${inline(x)}`);
    return parts.length ? `{ ${parts.join(', ')} }` : '{}';
  }
  return '""';
}
