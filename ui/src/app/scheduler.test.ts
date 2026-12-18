import assert from 'node:assert/strict';
import test from 'node:test';
import type { Schedule } from '../domain/config/types.gen';
import { readLastRuns, startScheduler } from './scheduler.ts';

const KEY = 'asterism.schedules.lastRun';

function memoryStorage(init: Record<string, number> = {}) {
  const m = new Map([[KEY, JSON.stringify(init)]]);
  return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v) };
}

const schedule = (id: string, enabled = true): Schedule => ({ id, name: id, project: 'web-app', agent: 'claude', prompt: 'p', interval_minutes: 30, enabled }) as Schedule;

/** 見張りを 1 回だけ回す（すぐ止める） */
async function tickOnce(list: Schedule[], storage: ReturnType<typeof memoryStorage>) {
  const inbox: string[] = [];
  const app = {
    ports: { config: { snapshot: async () => ({ config: { schedules: { list } } }) } },
    tasks: { repos: [{ name: 'web-app', root: '/r/web-app' }] },
    inbox: { add: (kind: string) => void inbox.push(kind) },
  } as unknown as Parameters<typeof startScheduler>[0];
  const stop = startScheduler(app, storage);
  stop();
  await new Promise((r) => setTimeout(r, 0));
  return inbox;
}

test('ID が constructor・__proto__ でも、初めて見たものとして数え始める', async () => {
  const storage = memoryStorage();
  await tickOnce([schedule('constructor'), schedule('__proto__'), schedule('toString')], storage);
  const last = readLastRuns(storage);
  for (const id of ['constructor', '__proto__', 'toString']) assert.equal(typeof last[id], 'number', id);
});

test('止めていた定期実行を戻すと、止めていた間の分を「しませんでした」にせず、今から数え始める', async () => {
  const storage = memoryStorage({ nightly: Date.now() - 24 * 60 * 60_000 });
  await tickOnce([schedule('nightly', false)], storage);
  assert.equal(readLastRuns(storage).nightly, undefined);
  const inbox = await tickOnce([schedule('nightly')], storage);
  assert.deepEqual(inbox, []);
  assert.ok(Date.now() - readLastRuns(storage).nightly < 1000);
});
