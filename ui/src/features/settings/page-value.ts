import type { ScopedRule } from '../../domain/config/snapshot';

/**
 * 「TOML でコピー」で出す、その画面の値。承認ルールは合成した値（`config.approval.rules` は空）ではなく
 * 階層ごとに別に持っているので、弱い階層から順に並べて差し込む
 */
export function pageValue(path: string[], value: unknown, rules: ScopedRule[]): unknown {
  if (path[0] !== 'approval') return value;
  const list = rules.map((r) => r.rule);
  if (path.length === 1 && typeof value === 'object' && value !== null) return { ...value, rules: list };
  if (path.length === 2 && path[1] === 'rules') return list;
  return value;
}
