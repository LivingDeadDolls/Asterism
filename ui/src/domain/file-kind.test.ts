import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileLook } from './file-kind.ts';

test('fileLook', () => {
  assert.equal(fileLook('.gitignore').kind, 'git');
  assert.equal(fileLook('.github-foo').kind, 'git', '.git で始まる名前は git');
  assert.equal(fileLook('favicon.svg').kind, 'image');
  assert.equal(fileLook('Logo.PNG').kind, 'image', '拡張子の大文字小文字は区別しない');
  assert.equal(fileLook('callback.ts').kind, 'code');
  assert.equal(fileLook('package.json').kind, 'data');
  assert.equal(fileLook('pnpm-lock.yaml').kind, 'lock', '名前で決まるものが拡張子より先');
  assert.equal(fileLook('README.md').kind, 'markdown');
  assert.deepEqual(fileLook('LICENSE'), { kind: 'document', color: '#8b98a5' });
  assert.equal(fileLook('.env.local').kind, 'document', '知らない拡張子は紙');
});
