import { slugify } from './slug.ts';

/**
 * 起動項目（⌄ の一番上の列）の入力欄の読み書き。
 * 環境変数は 1 行に 1 つ `名前=値`。空の行と `#` で始まる行は読まない。
 */

/** 環境変数の欄を読む。読めない行は errors に行番号（1 から）で返す */
export function parseEnv(text: string): { env: Record<string, string>; errors: number[] } {
  const env: Record<string, string> = {};
  const errors: number[] = [];
  text.split('\n').forEach((raw, i) => {
    const line = raw.trim();
    if (!line || line.startsWith('#')) return;
    const eq = line.indexOf('=');
    const name = eq > 0 ? line.slice(0, eq).trim() : '';
    if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) return errors.push(i + 1);
    env[name] = line.slice(eq + 1).trim();
  });
  return { env, errors };
}

export function formatEnv(env: Record<string, string> | undefined): string {
  return Object.entries(env ?? {})
    .map(([k, v]) => `${k}=${v}`)
    .join('\n');
}

/** 新しい起動項目の id（コマンド ID は launch.<id>）。表示名から作り、重なれば番号を付ける */
export function launcherName(label: string, taken: string[]): string {
  const base = slugify(label) || 'command';
  if (!taken.includes(base)) return base;
  let n = 2;
  while (taken.includes(`${base}-${n}`)) n++;
  return `${base}-${n}`;
}

/** コマンド行の最初の語（PATH にあるかを調べる名前） */
export function programOf(line: string): string {
  return line.trim().split(/\s+/)[0] ?? '';
}
