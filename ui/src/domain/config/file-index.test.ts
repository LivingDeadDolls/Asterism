import assert from 'node:assert/strict';
import test from 'node:test';
import { fileIndexOf } from './file-index.ts';
import type { ConfigWarning, Layer } from './snapshot.ts';

const P = 'keybindings.bindings';
const warn = (n: number, layer: Layer): ConfigWarning => ({ layer, path: `${P}[${n}]`, message: 'x' });

test('fileIndexOf: 捨てた要素もファイルの位置に数える', () => {
  // 捨てる前: [0 global, 1 repo, 2 repo(壊れて捨てた), 3 repo, 4 global(捨てた), 5 repo]
  // 捨てた後: [0 global, 1 repo, 2 repo, 3 repo]
  const prov: Record<string, Layer> = { [`${P}[0]`]: 'global', [`${P}[1]`]: 'repo', [`${P}[2]`]: 'repo', [`${P}[3]`]: 'repo' };
  const warnings = [warn(2, 'repo'), warn(4, 'global'), { layer: 'repo' as const, path: 'terminal.font_size', message: 'x' }];
  assert.equal(fileIndexOf(P, 1, prov, 'repo', warnings), 0);
  assert.equal(fileIndexOf(P, 2, prov, 'repo', warnings), 2, '前に捨てた repo の要素の分だけ後ろ');
  assert.equal(fileIndexOf(P, 3, prov, 'repo', warnings), 3, 'global の捨てた要素は数えない');
  assert.equal(fileIndexOf(P, 4, prov, 'repo', warnings), 4, '末尾（追加の位置）');
  assert.equal(fileIndexOf(P, 2, prov, 'repo', []), 1, '捨てた要素が無ければ今までどおり');
});
