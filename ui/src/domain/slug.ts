/**
 * タスク名からブランチ名・ディレクトリ名に使える slug を作る。英数字だけを残し、ほかは - でつなぐ。
 * 英数字が 1 つもない名前（日本語だけなど）は空文字を返すので、呼び出し側で連番にする。
 */
export function slugify(name: string): string {
  return name
    .normalize('NFKC')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 48)
    .replace(/-+$/, '');
}

/** 既存と重ならない slug（重なれば -2, -3 … を付ける）。 */
export function uniqueSlug(base: string, taken: string[]): string {
  if (!taken.includes(base)) return base;
  let n = 2;
  while (taken.includes(`${base}-${n}`)) n++;
  return `${base}-${n}`;
}
