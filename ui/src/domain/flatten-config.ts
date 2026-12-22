import type { WhenValue } from './when.ts';

/**
 * 設定を when 式の文脈のキー（`config.appearance.theme` など）に平らにする。
 * 値が真偽値・文字列・数値の葉だけを入れる（配列は丸ごと、`in` で使えるように）。
 */
export function flattenConfig(value: unknown, prefix = 'config'): Record<string, WhenValue> {
  const out: Record<string, WhenValue> = {};
  const walk = (v: unknown, key: string) => {
    if (typeof v === 'boolean' || typeof v === 'string' || typeof v === 'number') out[key] = v;
    else if (Array.isArray(v)) out[key] = v.filter((x) => ['boolean', 'string', 'number'].includes(typeof x)) as WhenValue[];
    else if (v && typeof v === 'object') for (const [k, x] of Object.entries(v)) walk(x, `${key}.${k}`);
  };
  walk(value, prefix);
  return out;
}
