import assert from 'node:assert/strict';
import test from 'node:test';
import { serialQueue } from './serial.ts';

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

test('送った順に 1 つずつ動き、遅いものの後ろの速いものも追い越さない', async () => {
  const run = serialQueue();
  const log: string[] = [];
  const job = (name: string, ms: number) => async () => {
    log.push(`start ${name}`);
    await wait(ms);
    log.push(`end ${name}`);
    return name;
  };
  const results = await Promise.all([run(job('a', 20)), run(job('b', 0)), run(job('c', 5))]);
  assert.deepEqual(results, ['a', 'b', 'c']);
  assert.deepEqual(log, ['start a', 'end a', 'start b', 'end b', 'start c', 'end c']);
});

test('失敗は呼んだものにだけ返り、後ろのものは動く', async () => {
  const run = serialQueue();
  const failed = run(async () => {
    throw new Error('nope');
  });
  const after = run(async () => 'ok');
  await assert.rejects(failed, /nope/);
  assert.equal(await after, 'ok');
});
