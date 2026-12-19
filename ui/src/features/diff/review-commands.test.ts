import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { AppContext } from '../../app/context';
import type { MenuAction, MenuItem } from '../../components/Menu.svelte';
import { registerReviewCommands } from './review-commands.ts';

interface Target {
  terminal: string;
  panel: string;
  agent: string;
  reason: string | null;
}

/** 送り先の候補（core の agent.targets）とチャットを選べる app。send で review.sendNotes を流し、出たメニューの行を menu に残す */
const appOf = (targets: Target[], chat: { real: boolean }, agentPrompt: (args: unknown) => unknown = () => ({ turn: 0 }), tabs: { value: string; title: string }[] = []) => {
  let run: ((a: Record<string, unknown>) => Promise<void>) | undefined;
  const calls: [string, unknown][] = [];
  const state = { removed: null as string[] | null, chatSent: 0, real: chat.real, at: undefined as unknown };
  const ui = { notice: '' };
  let menu: MenuAction[] | null = null;
  const app = {
    commands: {
      register: (c: { run: typeof run }) => ((run = c.run), () => {}),
      // 開いているタスクのタブ（パネルの ID とタブ名。タブの並び）
      get: (id: string) => (id === 'tab.focus' ? { id, argChoices: { panel: () => tabs } } : undefined),
    },
    tasks: { activeId: 't1' },
    reviewNotes: {
      list: () => [{ id: 'n1', path: 'a.ts', side: 'new', line: 1, excerpt: 'x', text: '直す' }],
      remove: async (_task: string, ids: string[]) => void (state.removed = ids),
    },
    ports: {
      core: {
        run: async (id: string, args: unknown) => {
          if (id === 'agent.targets') return targets;
          calls.push([id, args]);
          if (id === 'agent.prompt') return agentPrompt(args);
        },
      },
    },
    // 偽のエージェントのセッションも get では返り、送れば true になる
    sessions: { get: () => ({}), isReal: () => state.real, send: async () => (state.chatSent++, true) },
    ui,
  } as unknown as AppContext;
  registerReviewCommands(app, (items: MenuItem[], at) => {
    const [group] = items as MenuAction[];
    assert.equal(group.label, 'メモの送り先');
    menu = group.submenu as MenuAction[];
    state.at = at;
  });
  /** メニューの行を押す（押せない行は押せない） */
  const pick = async (label: string) => {
    const row = menu?.find((m) => m.label === label);
    assert.ok(row && !row.disabled, `${label} は押せる`);
    row.run!();
    await new Promise((r) => setTimeout(r, 0));
  };
  return { send: (a: Record<string, unknown> = {}) => run!(a), calls, state, ui, menu: () => menu, pick };
};

const claude = (terminal: string, reason: string | null = null): Target => ({ terminal, panel: 'agent-1', agent: 'claude', reason });

test('送り先が 1 つでもメニューを出し、選ぶまで送らない', async () => {
  const { send, calls, menu, state } = appOf([claude('t3')], { real: false });
  await send({ at: { x: 10, y: 20 } });
  assert.deepEqual(calls, [], '自動で送らない');
  assert.deepEqual(menu()?.map((m) => [m.label, m.disabled]), [['claude', false]]);
  assert.deepEqual(state.at, { x: 10, y: 20 }, 'ボタンの下に出す');
  assert.equal(state.removed, null);
});

test('動いているエージェントのターミナルと本物のチャットを並べ、送れないものは理由を添えて押せなくする', async () => {
  const { send, menu } = appOf([claude('t2', '承認待ちのため、送信しません'), claude('t3')], { real: true });
  await send();
  const rows = menu()!;
  // タブ名を引けない（タブが無い）ときは、エージェントの名前と番号で見分ける
  assert.deepEqual(rows.map((m) => [m.label, m.detail, m.disabled]), [
    ['claude', 'ターミナル 1', true],
    ['claude', 'ターミナル 2', false],
    ['チャット', undefined, undefined],
  ]);
  assert.match(rows[0].title!, /承認待ち/);
});

const at = (terminal: string, panel: string): Target => ({ terminal, panel, agent: 'claude', reason: null });

test('行にはタブ名を出し、タブの並びに並べる（core は t10 を t9 より前に返すことがある）', async () => {
  const tabs = [
    { value: 'p-research', title: 'claude' },
    { value: 'p-impl', title: 'claude 2' },
  ];
  const { send, menu, pick, calls } = appOf([at('t10', 'p-impl'), at('t9', 'p-research')], { real: false }, undefined, tabs);
  await send();
  assert.deepEqual(menu()?.map((m) => [m.label, m.detail]), [
    ['claude', 'ターミナル'],
    ['claude 2', 'ターミナル'],
  ]);
  await pick('claude 2');
  assert.deepEqual(calls.map(([, a]) => (a as { terminal: string }).terminal), ['t10'], 'タブ「claude 2」のターミナルに送る');
});

test('前面のコマンドに追従してタブ名が同じになったら、同じ名前のタブの中の何番目かを添える', async () => {
  const tabs = [
    { value: 'p-chat', title: 'Chat' },
    { value: 'p-research', title: 'claude' },
    { value: 'p-diff', title: 'Diff' },
    { value: 'p-impl', title: 'claude' },
  ];
  const { send, menu } = appOf([at('t10', 'p-impl'), at('t9', 'p-research')], { real: false }, undefined, tabs);
  await send();
  // タブの列の 4 番目ではなく、「claude」の 2 つ目
  assert.deepEqual(menu()?.map((m) => [m.label, m.detail]), [
    ['claude', '同じ名前の 1 つ目のタブ'],
    ['claude', '同じ名前の 2 つ目のタブ'],
  ]);
});

test('送り先でない同じ名前のタブも数える（見えているタブの何番目かと合わせる）', async () => {
  const tabs = [
    { value: 'p-other', title: 'claude' },
    { value: 'p-impl', title: 'claude' },
  ];
  const { send, menu } = appOf([at('t10', 'p-impl')], { real: false }, undefined, tabs);
  await send();
  assert.deepEqual(menu()?.map((m) => [m.label, m.detail]), [['claude', '同じ名前の 2 つ目のタブ']]);
});

test('開いていないタスクのメモでは、開いているタスクのタブ名を使わない（パネルの ID はタスクをまたいで重なる）', async () => {
  const { send, menu } = appOf([at('t9', 'p-research')], { real: false }, undefined, [{ value: 'p-research', title: 'shell' }]);
  await send({ task: 't2' });
  assert.deepEqual(menu()?.map((m) => [m.label, m.detail]), [['claude', 'ターミナル']]);
});

test('ターミナルを選ぶと、前面と承認待ちを確かめる agent.prompt で送り、送ったメモを消す', async () => {
  const { send, pick, calls, state, ui } = appOf([claude('t3')], { real: false });
  await send();
  await pick('claude');
  assert.deepEqual(calls.map(([id, a]) => [id, (a as { terminal: string }).terminal]), [['agent.prompt', 't3']]);
  assert.deepEqual(state.removed, ['n1']);
  assert.match(ui.notice, /ターミナルのエージェントに送信しました/);
});

test('選んだ時点で agent.prompt に断られたら（承認待ちになった・確認できない）、メモを残して理由を出す', async () => {
  const { send, pick, state, ui } = appOf([claude('t3')], { real: false }, () => {
    throw new Error('ターミナル t3 のエージェントは承認待ちかどうかを確認できないため、送信しません。送信していません');
  });
  await send();
  await pick('claude');
  assert.equal(state.removed, null, 'メモは消さない');
  assert.match(ui.notice, /確認できないため、送信しません/);
  assert.match(ui.notice, /メモは残っています/);
});

test('チャットを選ぶと本物のエージェントに送る。選ぶまでにチャットが終わっていたら送らずにメモを残す', async () => {
  const ok = appOf([], { real: true });
  await ok.send();
  await ok.pick('チャット');
  assert.equal(ok.state.chatSent, 1);
  assert.deepEqual(ok.state.removed, ['n1']);

  const gone = appOf([], { real: true });
  await gone.send();
  gone.state.real = false;
  await gone.pick('チャット');
  assert.equal(gone.state.chatSent, 0);
  assert.equal(gone.state.removed, null);
  assert.match(gone.ui.notice, /メモは残っています/);
});

test('どの送り先にも送れない（終わった・承認待ちかを確認できない）ときは、メニューにクリップボードを足して行き止まりにしない', async () => {
  const copied: string[] = [];
  Object.defineProperty(globalThis, 'navigator', { value: { clipboard: { writeText: async (t: string) => void copied.push(t) } }, configurable: true });
  const { send, pick, menu, state, ui } = appOf([claude('t3', '承認待ちかどうかを確認できないため、送信しません')], { real: false });
  await send();
  assert.deepEqual(menu()?.map((m) => (typeof m === 'string' ? m : m.label)), ['claude', 'separator', 'クリップボードにコピー']);
  await pick('クリップボードにコピー');
  assert.equal(copied.length, 1);
  assert.equal(state.removed, null, 'メモは消さない');
  assert.match(ui.notice, /クリップボード/);
  // 送れる先があれば足さない
  const ok = appOf([claude('t3')], { real: false });
  await ok.send();
  assert.deepEqual(ok.menu()?.map((m) => m.label), ['claude']);
});

test('送り先を渡せば、メニューを出さずにそこへ送る（パレットやキーから）', async () => {
  const { send, calls, menu } = appOf([claude('t3')], { real: false });
  await send({ target: 't3' });
  assert.equal(menu(), null);
  assert.deepEqual(calls.map(([id]) => id), ['agent.prompt']);
});

test('送り先が 1 つも無い（偽のエージェントのチャットしかない）なら、クリップボードに写し、メモを残す', async () => {
  const copied: string[] = [];
  Object.defineProperty(globalThis, 'navigator', { value: { clipboard: { writeText: async (t: string) => void copied.push(t) } }, configurable: true });
  const { send, state, ui, menu } = appOf([], { real: false });
  await send();
  assert.equal(menu(), null);
  assert.equal(state.chatSent, 0, '偽のエージェントに送って成功扱いにしない');
  assert.equal(state.removed, null, 'メモは消さない');
  assert.equal(copied.length, 1);
  assert.match(ui.notice, /クリップボード/);
});
