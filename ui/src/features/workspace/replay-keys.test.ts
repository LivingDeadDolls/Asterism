// node --test で実行する（Node の型除去で TS のまま動かす）
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CommandRegistry } from '../../app/commands.ts';
import type { Keybinding } from '../../domain/config/types.gen';
import { LayoutGate } from './layout-gate.ts';

// keyboard.ts は window のキー入力を見る。Node には無いので、イベントを送れる偽物を置く
Object.assign(globalThis, { window: new EventTarget(), HTMLElement: class {} });
const { installKeybindings } = await import('../../app/keyboard.ts');

// 保留したキーは 1 つずつ setTimeout を挟んで流すので、少し待つ
const tick = () => new Promise((r) => setTimeout(r, 20));
const press = (key: string) =>
  window.dispatchEvent(Object.assign(new Event('keydown', { cancelable: true }), { key, metaKey: true, ctrlKey: false, altKey: false, shiftKey: false, isComposing: false }));
/** タスクごとの設定: ⌘T は terminal.new に args.command を渡し、ユーザーコマンド user.build はタスクごとにコマンド行が違う */
const configOf = (task: string) => ({
  bindings: [
    { key: 'cmd+t', command: 'terminal.new', args: { command: `${task} のコマンド` } },
    { key: 'cmd+b', command: 'user.build' },
    { key: 'cmd+3', command: 'task.go', args: { task: 'c' } },
  ] as Keybinding[],
  build: `${task} のビルド`,
});

/** 作業画面（LayoutGate・コマンドの登録）と設定の読み込みをまねる: タスク a を開いた状態から始める */
function setup() {
  const s = { active: 'a', loaded: 'a', config: configOf('a'), ran: [] as string[] };
  const gate = new LayoutGate();
  gate.show('a');
  const commands = new CommandRegistry();
  // terminal.new（workspace-commands.ts）と同じく、配置を出し終えるまで後回しにする
  commands.register({ id: 'terminal.new', title: '', run: (a) => gate.run(s.active, () => s.ran.push(`${s.active}: ${String(a.command)}`)) });
  // ユーザーコマンド（user-commands.ts）と同じく、設定ごとに登録し直し、後回しにしたら呼び直す
  const registerBuild = (line: string) =>
    commands.register({ id: 'user.build', title: '', run: (a) => gate.run(s.active, () => s.ran.push(`${s.active}: ${line}`), () => commands.run('user.build', a)) });
  let offBuild = registerBuild(s.config.build);
  // タスクの切り替え（読み込み済みのタスクへ。設定はすぐ揃う）
  commands.register({
    id: 'task.go',
    title: '',
    run: (a) => {
      s.active = s.loaded = String(a.task);
      s.config = configOf(s.active);
      gate.show(s.active);
    },
  });
  const keys = installKeybindings(
    () => s.config.bindings,
    commands,
    () => (s.loaded === s.active ? null : s.active),
    () => s.active,
  );
  /** 開くタスクを変える（設定を読み終えるまでは前のタスクの設定のまま、配置を外す） */
  const switchTo = (task: string) => {
    s.active = task;
    gate.show(null);
  };
  /** 設定を読み終える: App の effect（キーを流す）→ Workspace の effect（ユーザーコマンドの登録し直し・配置を出す）の順 */
  const loaded = () => {
    s.loaded = s.active;
    s.config = configOf(s.active);
    keys.flush(s.active);
    offBuild();
    offBuild = registerBuild(s.config.build);
    gate.show(s.active);
  };
  return { s, keys, switchTo, loaded };
}

test('タスクを切り替えた直後に押したキーは、切り替え先のキー割り当て（引数）で実行する', async (t) => {
  const { s, keys, switchTo, loaded } = setup();
  t.after(keys.uninstall);
  switchTo('b');
  press('t'); // ここで a の割り当てから引数を決めると、b の作業フォルダで a のコマンドが流れていた
  press('b');
  await tick();
  assert.deepEqual(s.ran, [], '設定を読み終えるまでは流さない');
  loaded();
  await tick();
  // ユーザーコマンドも、登録し直した b の定義で流す（登録し直す前に引くと a の定義を掴む）
  assert.deepEqual(s.ran, ['b: b のコマンド', 'b: b のビルド']);
});

test('読み込みを待つ間に押したキーは押した順に全部流し、ほかのタスクへ移ったら捨てる', async (t) => {
  const { s, keys, switchTo, loaded } = setup();
  t.after(keys.uninstall);
  switchTo('b');
  press('t');
  press('t');
  loaded();
  await tick();
  assert.deepEqual(s.ran, ['b: b のコマンド', 'b: b のコマンド']);

  s.ran.length = 0;
  switchTo('c');
  press('t');
  switchTo('d'); // c の設定を読み終える前に d へ移った
  loaded();
  await tick();
  assert.deepEqual(s.ran, []);
});

test('流している途中のキーがタスクを切り替えたら、残りのキーは切り替えた先で実行しない', async (t) => {
  const { s, keys, switchTo, loaded } = setup();
  t.after(keys.uninstall);
  switchTo('b');
  press('3'); // 読み込み済みのタスク c へ移る
  press('b'); // b の割り当ての user.build。c で流すと、c の作業フォルダで b のコマンドが動く
  loaded();
  await tick();
  await tick();
  assert.equal(s.active, 'c');
  assert.deepEqual(s.ran, []);
});
