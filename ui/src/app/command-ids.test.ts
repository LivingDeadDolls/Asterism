// 画面のコマンドの ID が、core のコマンド（core-commands.json）の ID と重ならないこと。
// 重なると、core の中継を登録するところで例外になり、画面の初期化が止まる（P3-1 の worktree.remove で起きた）。
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import test from 'node:test';

const src = new URL('..', import.meta.url).pathname;

/** src の下の .ts と .svelte（テストを除く）。 */
function files(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = join(dir, e.name);
    if (e.isDirectory()) return files(p);
    return /\.(ts|svelte)$/.test(e.name) && !e.name.endsWith('.test.ts') ? [p] : [];
  });
}

test('画面で登録するコマンドの ID は、core のコマンドの ID と重ならない', () => {
  const core = new Set((JSON.parse(readFileSync(join(src, 'domain/core-commands.json'), 'utf8')) as { id: string }[]).map((c) => c.id));
  const screen = files(join(src, 'features'))
    .concat(files(join(src, 'app')))
    .flatMap((f) => [...readFileSync(f, 'utf8').matchAll(/commands\.register\(\{\s*id: '([\w.]+)'/g)].map((m) => m[1]));
  assert.ok(screen.length > 30, `画面のコマンドを見つけられていない（${screen.length} 件）`);
  assert.deepEqual(
    screen.filter((id) => core.has(id)),
    [],
  );
});
