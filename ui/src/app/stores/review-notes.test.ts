import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ReviewNote } from '../../domain/review-notes.ts';
import { readTaskMeta, type Task } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort.ts';
import { ReviewNotesStore } from './review-notes.svelte.ts';

const note = (id: string): ReviewNote => ({ id, path: 'a.ts', side: 'new', line: 1, excerpt: 'x', text: id });

/** core の task.list・task.editMetaList（Rust と同じく 1 回の呼び出しで当てる）だけを持つ偽物と、それを共有するウィンドウ（一覧を取り直すまでは、そのウィンドウの写しは古いまま） */
function setup() {
  let meta: Record<string, unknown> = {};
  let fail = false;
  const core = {
    run: async (id: string, a: { key: string; put?: ReviewNote; remove?: ReviewNote[] }) => {
      if (id === 'task.list') return [{ id: 'web-app/t', project: 'web-app', title: 't', done: false, meta }];
      if (id !== 'task.editMetaList') throw new Error(`${id} は使わない`);
      if (fail) throw new Error('書けなかった');
      const gone = new Set((a.remove ?? []).map((n) => JSON.stringify(n)));
      const list = ((meta[a.key] as ReviewNote[] | undefined) ?? []).filter((n) => !gone.has(JSON.stringify(n)));
      const put = a.put;
      const next = put ? (list.some((n) => n.id === put.id) ? list.map((n) => (n.id === put.id ? put : n)) : [...list, put]) : list;
      meta = { ...meta, [a.key]: next.length ? next : undefined };
      return next;
    },
  } as unknown as CorePort;
  const window = () => {
    let task = { id: 'web-app/t', kind: 'task' } as unknown as Task;
    const store = new ReviewNotesStore(core, () => task);
    /** core のイベントで一覧を取り直した */
    const refresh = () => (task = { ...task, reviewNotes: readTaskMeta(meta).reviewNotes });
    return { store, refresh };
  };
  return { window, saved: () => ((meta.reviewNotes as ReviewNote[] | null) ?? []).map((n) => n.id), failSaves: () => (fail = true) };
}

const ids = (notes: ReviewNote[]) => notes.map((n) => n.id);

test('最初のメモを足した後に別のウィンドウで全部消したら、一覧を取り直したときに消えたメモを出さない', async () => {
  const { window, saved } = setup();
  const a = window();
  const b = window();
  await a.store.put('web-app/t', note('n1'));
  b.refresh();
  await b.store.remove('web-app/t', b.store.list('web-app/t'));
  assert.deepEqual(saved(), []);
  a.refresh();
  assert.deepEqual(ids(a.store.list('web-app/t')), []);
});

test('最初のメモの保存に失敗したら、一覧を取り直したときに書けなかったメモを出さない', async () => {
  const { window, failSaves } = setup();
  const a = window();
  failSaves();
  await assert.rejects(a.store.put('web-app/t', note('n1')));
  a.refresh();
  assert.deepEqual(ids(a.store.list('web-app/t')), []);
});

test('別のウィンドウが足したメモを、こちらで足したときに消さない（一覧を取り直す前でも）', async () => {
  const { window, saved } = setup();
  const a = window();
  const b = window();
  await a.store.put('web-app/t', note('n1'));
  b.refresh();
  await b.store.put('web-app/t', note('n2'));
  await a.store.put('web-app/t', note('n3'));
  assert.deepEqual(saved(), ['n1', 'n2', 'n3']);
});

test('保存した後に一覧を取り直したら、別のウィンドウのメモも出す', async () => {
  const { window } = setup();
  const a = window();
  const b = window();
  await a.store.put('web-app/t', note('n1'));
  b.refresh();
  await b.store.put('web-app/t', note('n2'));
  a.refresh();
  assert.deepEqual(a.store.list('web-app/t').map((n) => n.id), ['n1', 'n2']);
});

test('消すのは指定した ID だけ。こちらで見ていない別のウィンドウのメモは残す', async () => {
  const { window, saved } = setup();
  const a = window();
  const b = window();
  await a.store.put('web-app/t', note('n1'));
  await b.store.put('web-app/t', note('n2'));
  await a.store.remove('web-app/t', a.store.list('web-app/t'));
  assert.deepEqual(saved(), ['n2']);
});

test('2 つのウィンドウが同時に足しても、片方の保存がもう片方を消さない', async () => {
  const { window, saved } = setup();
  const a = window();
  const b = window();
  await Promise.all([a.store.put('web-app/t', note('n1')), b.store.put('web-app/t', note('n2'))]);
  assert.deepEqual(saved().sort(), ['n1', 'n2']);
});

test('送った時点のメモを消しても、送っている間に別のウィンドウで書き換えたメモは残す', async () => {
  const { window, saved } = setup();
  const a = window();
  const b = window();
  await a.store.put('web-app/t', note('n1'));
  const sent = a.store.list('web-app/t');
  b.refresh();
  await b.store.put('web-app/t', { ...note('n1'), text: '書き換えた' });
  await a.store.remove('web-app/t', sent);
  assert.deepEqual(saved(), ['n1']);
});

test('同じウィンドウで続けて書いても、先に書いた分を消さない', async () => {
  const { window, saved } = setup();
  const a = window();
  await Promise.all([a.store.put('web-app/t', note('n1')), a.store.put('web-app/t', note('n2'))]);
  assert.deepEqual(saved(), ['n1', 'n2']);
  assert.deepEqual(a.store.list('web-app/t').map((n) => n.id), ['n1', 'n2'], '取り直す前も書いた分を出す');
});
