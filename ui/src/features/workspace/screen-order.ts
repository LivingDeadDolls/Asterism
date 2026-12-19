/**
 * タブのグループを、画面上の位置の順（左から右、同じ列なら上から下）に並べる。
 * dockview の `panels` はグループを作った順なので、ドラッグで左に分けたグループが後ろに来る。番号を見た目と合わせるために使う。
 */
export function inScreenOrder<G>(groups: readonly G[], rect: (g: G) => { left: number; top: number }): G[] {
  // 1px 未満の差は同じ列・同じ行とみなす（分割の境目の端数）
  const key = (g: G) => {
    const r = rect(g);
    return [Math.round(r.left), Math.round(r.top)] as const;
  };
  return [...groups].sort((a, b) => {
    const [al, at] = key(a);
    const [bl, bt] = key(b);
    return al - bl || at - bt;
  });
}
