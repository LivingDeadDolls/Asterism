import assert from 'node:assert/strict';
import test from 'node:test';
import { findPathLinks, toWorktreePath } from './terminal-links.ts';

test('行・列つきのパス、./ と絶対パスを見つけ、URL と拡張子の無い単語の並びは数えない', () => {
  const links = findPathLinks('error at src/app.ts:12:3 and ./scripts/run, see https://x.dev/a/b.js or and/or /w/web/README.md:4 package.json:7 e.g. a.b');
  assert.deepEqual(
    links.map(({ path, line }) => ({ path, line })),
    [{ path: 'src/app.ts', line: 12 }, { path: './scripts/run', line: undefined }, { path: '/w/web/README.md', line: 4 }, { path: 'package.json', line: 7 }],
  );
  const first = links[0];
  assert.equal('error at src/app.ts:12:3 and'.slice(first.start, first.end), 'src/app.ts:12:3');
});

test('ワークツリーからの相対パスにする（外の絶対パスと ../ は開けない）', () => {
  assert.equal(toWorktreePath('/w/web/src/a.ts', '/w/web'), 'src/a.ts');
  assert.equal(toWorktreePath('/etc/hosts', '/w/web'), null);
  assert.equal(toWorktreePath('./src/a.ts', '/w/web'), 'src/a.ts');
  assert.equal(toWorktreePath('../x.ts', '/w/web'), null);
  // 途中の .. でワークツリーの外へ出るものは開かない。中に収まるものは畳む
  assert.equal(toWorktreePath('src/../../x.ts', '/w/web'), null);
  assert.equal(toWorktreePath('/w/web/src/../../other/x.ts', '/w/web'), null);
  assert.equal(toWorktreePath('src/../lib/./a.ts', '/w/web'), 'lib/a.ts');
});
