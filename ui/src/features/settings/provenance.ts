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
