/** 設定のテンプレート（例: `asterism/{slug}`）に値を入れる。知らない変数と空の値は消し、余った区切り文字も詰める。 */
export function expandTemplate(template: string, vars: Record<string, string | undefined>): string {
  const out = template
    .replace(/\{(\w+)\}/g, (_, name: string) => vars[name] ?? '')
    .replace(/([/-])\1+/g, '$1')
    .replace(/(^|\/)-|-(?=\/|$)/g, '$1')
    .replace(/(.)\/$/, '$1');
  // 絶対パス（/ で始まるテンプレート）以外は、変数が空で残った先頭の / を消す
  return template.startsWith('/') ? out : out.replace(/^\//, '');
}

/** テンプレートの {date} に入れる値（YYYYMMDD）。 */
export function dateStamp(d = new Date()): string {
  return `${d.getFullYear()}${String(d.getMonth() + 1).padStart(2, '0')}${String(d.getDate()).padStart(2, '0')}`;
}
