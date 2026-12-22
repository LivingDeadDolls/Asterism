import assert from 'node:assert/strict';
import test from 'node:test';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreLayoutAdapter } from './CoreLayoutAdapter.ts';

function memoryStorage(init: Record<string, string> = {}) {
  const m = new Map(Object.entries(init));
  return {
    getItem: (k: string) => m.get(k) ?? null,
    setItem: (k: string, v: string) => void m.set(k, v),
    key: (i: number) => [...m.keys()][i] ?? null,
    get length() {
      return m.size;
    },
    map: m,
  };
}

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

test('初めの 1 回だけ localStorage の配置を取り込み、古いキーは残す', async () => {
  const core = new FakeCoreAdapter();
  const storage = memoryStorage({ 'asterism.layout.web-app/a': JSON.stringify({ grid: 1 }), 'asterism.layout.bad': '{' });
  const layouts = new CoreLayoutAdapter(core, storage);
  await layouts.init();
  assert.deepEqual(layouts.load('web-app/a'), { grid: 1 });
  assert.equal(layouts.load('bad'), null, '読めない古い配置は取り込まない');
  assert.deepEqual(await core.run('layout.list', {}), { 'web-app/a': { grid: 1 } });
  assert.ok(storage.map.has('asterism.layout.web-app/a'), '古いキーは消さない');
});

test('書くのは少し待ってまとめる。読むのは手元の写しから', async () => {
  const core = new FakeCoreAdapter();
  const layouts = new CoreLayoutAdapter(core, memoryStorage());
  await layouts.init();
  let writes = 0;
  const run = core.run.bind(core);
  core.run = async (id, args) => {
    if (id === 'layout.save') writes++;
    return run(id, args);
  };
  for (let i = 0; i < 5; i++) layouts.save('p/a', { grid: i });
  assert.deepEqual(layouts.load('p/a'), { grid: 4 }, 'すぐに読める');
  await wait(700);
  assert.equal(writes, 1, '続けて変えても 1 回だけ書く');
  assert.deepEqual(await run('layout.list', {}), { 'p/a': { grid: 4 } });
  layouts.forget('p/a');
  await wait(700);
  assert.deepEqual(await run('layout.list', {}), {});
});
