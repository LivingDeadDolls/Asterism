/** 作業ツリーからの相対パスの親（一番上なら空）。 */
export const parentOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf('/')));

/** 名前（最後の部分）。 */
export const baseName = (path: string) => path.slice(path.lastIndexOf('/') + 1);

/** フォルダ（空なら一番上）の下の名前。 */
export const childPath = (dir: string, name: string) => (dir ? `${dir}/${name}` : name);

/** 一番上（root）からの絶対パス。 */
export const absolutePath = (root: string, path: string) => (path ? `${root.replace(/\/$/, '')}/${path}` : root);

/** エクスプローラーで入れた名前（1 つのファイル・フォルダの名前）の問題。無ければ null（作業ツリーの外かは core でも確かめる） */
export function nameProblem(name: string): string | null {
  if (!name) return '名前を入力してください';
  if (name.includes('/')) return '名前に / は使えません';
  if (name === '.' || name === '..') return `${name} は名前に使えません`;
  if (name.toLowerCase() === '.git') return '.git は名前に使えません';
  return null;
}
