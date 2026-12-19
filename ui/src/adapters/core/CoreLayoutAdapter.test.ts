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
const CLEARED = '@asterism/layoutsClearedForEmptyDefault';
/** 前の既定で保存した配置を 1 回だけ消す処理を、もう済ませた core */
async function clearedCore() {
  const core = new FakeCoreAdapter();
  await core.run('layout.save', { key: CLEARED, layout: { done: true } });
  return core;
}

test('初めの 1 回だけ localStorage の配置を取り込み、古いキーは残す', async () => {
  const core = await clearedCore();
  const storage = memoryStorage({ 'asterism.layout.web-app/a': JSON.stringify({ grid: 1 }), 'asterism.layout.bad': '{' });
  const layouts = new CoreLayoutAdapter(core, storage);
  await layouts.init();
  assert.deepEqual(layouts.load('web-app/a'), { grid: 1 });
  assert.equal(layouts.load('bad'), null, '読めない古い配置は取り込まない');
  assert.deepEqual(await core.run('layout.list', {}), { [CLEARED]: { done: true }, 'web-app/a': { grid: 1 } });
  assert.ok(storage.map.has('asterism.layout.web-app/a'), '古いキーは消さない');
});

test('書くのは少し待ってまとめる。読むのは手元の写しから', async () => {
  const core = await clearedCore();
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
  assert.deepEqual(await run('layout.list', {}), { [CLEARED]: { done: true }, 'p/a': { grid: 4 } });
  layouts.forget('p/a');
  await wait(700);
  assert.deepEqual(await run('layout.list', {}), { [CLEARED]: { done: true } });
});

test('前の既定（Chat・Diff・Terminal）で保存した配置は 1 回だけ全部消す。@ で始まるもの（別ウィンドウの大きさ）は残す', async () => {
  const core = new FakeCoreAdapter();
  await core.run('layout.save', { key: 'web-app/fix-login', layout: { grid: 1 } });
  await core.run('layout.save', { key: '@window/task', layout: { w: 800 } });
  await new CoreLayoutAdapter(core, memoryStorage({ 'asterism.layout.importedToCore': '1' })).init();
  assert.deepEqual(await core.run('layout.list', {}), { '@window/task': { w: 800 }, [CLEARED]: { done: true } });
  // 2 回目からは消さない（その後に開いたタブは覚えて戻す）
  await core.run('layout.save', { key: 'web-app/fix-login', layout: { grid: 2 } });
  const again = new CoreLayoutAdapter(core, memoryStorage({ 'asterism.layout.importedToCore': '1' }));
  await again.init();
  assert.deepEqual(again.load('web-app/fix-login'), { grid: 2 });
});

test('別のウィンドウで消した配置（最後のタブを閉じた）は、読み直したら手元の写しからも消す', async () => {
  const core = await clearedCore();
  const storage = () => memoryStorage({ 'asterism.layout.importedToCore': '1' });
  const mine = new CoreLayoutAdapter(core, storage());
  const other = new CoreLayoutAdapter(core, storage());
  await core.run('layout.save', { key: 'web-app/a', layout: { grid: 1 } });
  await Promise.all([mine.init(), other.init()]);
  other.forget('web-app/a');
  await wait(700);
  // 窓に戻ったとき（focus）の読み直し
  await mine['refresh']();
  assert.equal(mine.load('web-app/a'), null, '古い配置を戻さない');
});

test('読み直しても、まだ書いていない手元の配置は消さない', async () => {
  const core = await clearedCore();
  const layouts = new CoreLayoutAdapter(core, memoryStorage({ 'asterism.layout.importedToCore': '1' }));
  await layouts.init();
  layouts.save('web-app/new', { grid: 1 });
  await layouts['refresh']();
  assert.deepEqual(layouts.load('web-app/new'), { grid: 1 });
  await wait(700);
});
