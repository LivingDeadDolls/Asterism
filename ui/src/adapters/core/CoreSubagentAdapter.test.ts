import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort.ts';
import { CoreSubagentAdapter } from './CoreSubagentAdapter.ts';

const repo = { name: 'web', root: '/repos/web', git: true };
const task: Task = { id: 'web/fix', repo, slug: 'fix', title: 'Fix', agent: 'claude' };
const other: Task = { ...task, id: 'web/other', slug: 'other' };

test('そのタスクのターミナルのサブエージェントだけを出し、そのタスクの知らせで取り直し、記録は core で読む', async () => {
  const ran: [string, unknown][] = [];
  const core = {
    run: async (id: string, args: unknown) => {
      ran.push([id, args]);
      if (id === 'agentHistory.subagentTranscript') return '[エージェント]\n2 件です';
      return [
        { id: 't1', task: 'web/fix', subagents: [{ id: 'a1', kind: 'Explore', description: '探す', status: 'done', started: 1, ended: 2, lastMessage: '見つけた', transcript: '/h/agent-a1.jsonl' }] },
        { id: 't2', task: 'web/fix' },
        { id: 't3', task: 'web/other', subagents: [{ id: 'a9', kind: 'x', description: '', status: 'running', started: 1 }] },
      ];
    },
  } as unknown as CorePort;
  let send: (task: string) => void = () => {};
  const a = new CoreSubagentAdapter(core, (on) => ((send = on), () => {}));

  const list = await a.list(task);
  assert.deepEqual(list, [{ id: 'a1', name: 'Explore', status: 'done', task: '探す', lastMessage: '見つけた', started: 1, ended: 2, transcript: '/h/agent-a1.jsonl' }]);
  assert.equal((await a.list(other))[0].lastMessage, '', '最後の発言が無ければ空');

  let hits = 0;
  a.watch(task, () => hits++);
  send('web/other');
  send('web/fix');
  assert.equal(hits, 1);

  assert.equal(await a.transcript(list[0]), '[エージェント]\n2 件です');
  assert.deepEqual(ran.at(-1), ['agentHistory.subagentTranscript', { path: '/h/agent-a1.jsonl' }]);
  assert.equal(await a.transcript({ ...list[0], transcript: undefined }), null, '記録の場所が無ければ聞かない');
});
