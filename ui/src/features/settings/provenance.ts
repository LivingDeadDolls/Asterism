import type { Layer } from '../../domain/config/snapshot';

const RANK: Record<Layer, number> = { default: 0, global: 1, repo: 2, task: 3 };

/** そのキー（とその下）の値を決めた、いちばん強い階層。記録がなければ既定値。 */
export function layerOf(provenance: Record<string, Layer>, path: string): Layer {
  let best: Layer = 'default';
  for (const [key, layer] of Object.entries(provenance)) {
    const under = key === path || key.startsWith(`${path}.`) || key.startsWith(`${path}[`);
    if (under && RANK[layer] > RANK[best]) best = layer;
  }
  return best;
}

/** その階層が自分で書いた配列要素だけを取り出す（keybindings のように全階層を連結する配列用）。 */
export function ownItems<T>(items: T[], provenance: Record<string, Layer>, path: string, layer: Layer): T[] {
  return items.filter((_, i) => provenance[`${path}[${i}]`] === layer);
}
