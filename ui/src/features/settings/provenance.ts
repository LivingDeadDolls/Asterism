import type { Layer } from '../../domain/config/snapshot';
import type { RepoRef } from '../../domain/task';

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

/** プロジェクトごとの、そのリポジトリの文脈（タスクなし）で読んだ設定の来歴 */
export interface RepoProvenance {
  repo: RepoRef;
  provenance: Record<string, Layer>;
}

/** path（とその下）の値を、リポジトリの階層で決めているプロジェクト */
export function overridingRepos(all: RepoProvenance[], path: string): RepoRef[] {
  return all.filter((r) => layerOf(r.provenance, path) === 'repo').map((r) => r.repo);
}
