import type { ConfigWarning, Layer } from './snapshot';

/**
 * 合わせた配列（`path`。全階層の要素を並べたもの）の i 番目が、その階層 `layer` のファイルの中で何番目か。
 * 解決で捨てた要素（不正な値。警告の `path[n]` の n は捨てる前の番号）も、ファイルには残っているので数に入れる。
 */
export function fileIndexOf(path: string, i: number, provenance: Record<string, Layer>, layer: Layer, warnings: ConfigWarning[]): number {
  const at = new RegExp(`^${path.replace(/[.[\]]/g, '\\$&')}\\[(\\d+)\\]$`);
  const dropped = warnings
    .flatMap((w) => {
      const n = at.exec(w.path)?.[1];
      return n === undefined ? [] : [{ index: Number(n), layer: w.layer }];
    })
    .sort((a, b) => a.index - b.index);
  // 捨てる前の番号に戻す（i より前に捨てた要素の分だけ後ろへ）
  let original = i;
  for (const d of dropped) if (d.index <= original) original++;
  let n = dropped.filter((d) => d.index < original && d.layer === layer).length;
  for (let j = 0; j < i; j++) if ((provenance[`${path}[${j}]`] ?? 'default') === layer) n++;
  return n;
}
