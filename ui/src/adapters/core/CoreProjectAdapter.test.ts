import assert from 'node:assert/strict';
import test from 'node:test';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreProjectAdapter } from './CoreProjectAdapter.ts';

const builtin = { list: async () => [{ name: 'web-app', root: '/d/web-app' }, { name: 'cli-tool', root: '/d/cli-tool' }] };

function memoryStorage(init: Record<string, string> = {}) {
  const m = new Map(Object.entries(init));
  return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), map: m };
}

test('初めの 1 回だけ、localStorage の追加・除外を core に取り込み、古いキーは残す', async () => {
  const core = new FakeCoreAdapter();
  const storage = memoryStorage({
    'asterism.projects': JSON.stringify([{ name: 'mine', root: '/w/mine' }]),
    'asterism.projects.hidden': JSON.stringify(['/d/cli-tool']),
  });
  const projects = new CoreProjectAdapter(core, builtin, storage);
  assert.deepEqual(await projects.list(), [
    { name: 'web-app', root: '/d/web-app' },
    { name: 'mine', root: '/w/mine' },
  ]);
  assert.equal(storage.map.get('asterism.projects.importedToCore'), '1');
  assert.ok(storage.map.has('asterism.projects'), '古いキーは消さない');

  // 2 回目の起動: 取り込み済みなので、localStorage に足しても読まない。外したデモは seed で戻らない
  storage.setItem('asterism.projects', JSON.stringify([{ name: 'late', root: '/w/late' }]));
  const again = new CoreProjectAdapter(core, builtin, storage);
  assert.deepEqual((await again.list()).map((p) => p.name), ['web-app', 'mine']);
});

test('準備が 1 回失敗しても、次の呼び出しでやり直す', async () => {
  const core = new FakeCoreAdapter();
  let failOnce = true;
  const flaky = { list: async () => (failOnce ? ((failOnce = false), Promise.reject(new Error('まだ読めない'))) : builtin.list()) };
  const projects = new CoreProjectAdapter(core, flaky, memoryStorage());
  await assert.rejects(projects.list(), /まだ読めない/);
  assert.deepEqual((await projects.list()).map((p) => p.name), ['web-app', 'cli-tool']);
});

test('追加・削除は core のコマンドを通る', async () => {
  const core = new FakeCoreAdapter();
  const projects = new CoreProjectAdapter(core, builtin, memoryStorage());
  assert.deepEqual(await projects.add('/w/web-app'), { name: 'web-app-2', root: '/w/web-app' });
  await projects.remove({ name: 'cli-tool', root: '/d/cli-tool' });
  assert.deepEqual((await projects.list()).map((p) => p.name), ['web-app', 'web-app-2']);
});
