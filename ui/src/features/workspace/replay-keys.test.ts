// node --test で実行する（Node の型除去で TS のまま動かす）
import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { CommandRegistry } from '../../app/commands';
import type { CommandArgs } from '../../domain/command';
import type { Keybinding } from '../../domain/config/types.gen';
import { LayoutGate } from './layout-gate.ts';

// keyboard.ts は window のキー入力を見る。Node には無いので、イベントを送れる偽物を置く
Object.assign(globalThis, { window: new EventTarget(), HTMLElement: class {} });
const { installKeybindings } = await import('../../app/keyboard.ts');

const tick = () => new Promise((r) => setTimeout(r));
const press = (key: string) =>
  window.dispatchEvent(Object.assign(new Event('keydown', { cancelable: true }), { key, metaKey: true, ctrlKey: false, altKey: false, shiftKey: false, isComposing: false }));
const newTerminal = (command: string): Keybinding[] => [{ key: 'cmd+t', command: 'terminal.new', args: { command } }];

/** 作業画面（LayoutGate）と設定の読み込みをまねる: タスク a を開いた状態から始める */
function setup() {
  const s = { active: 'a', loaded: 'a', bindings: newTerminal('a のコマンド'), ran: [] as string[] };
  const gate = new LayoutGate();
  gate.show('a');
  // terminal.new の実行と同じく、配置を出し終えるまで後回しにする
  const commands = {
    currentContext: () => ({}),
    run: (_id: string, args: CommandArgs) => (gate.run(s.active, () => s.ran.push(`${s.active}: ${String(args.command)}`)), true),
  } as unknown as CommandRegistry;
  const keys = installKeybindings(() => s.bindings, commands, () => (s.loaded === s.active ? null : s.active));
  /** 開くタスクを変える（設定を読み終えるまでは前のタスクの設定のまま、配置を外す） */
  const switchTo = (task: string) => {
    s.active = task;
    gate.show(null);
  };
  /** 設定を読み終えて配置を出す（App の effect → Workspace の effect と同じ順） */
  const loaded = (bindings: Keybinding[]) => {
    s.loaded = s.active;
    s.bindings = bindings;
    keys.flush(s.active);
    gate.show(s.active);
  };
  return { s, keys, switchTo, loaded };
}

test('タスクを切り替えた直後に押したキーは、切り替え先のキー割り当て（引数）で実行する', async () => {
  const { s, keys, switchTo, loaded } = setup();
  switchTo('b');
  press('t'); // ここで a の割り当てから引数を決めると、b の作業フォルダで a のコマンドが流れていた
  await tick();
  assert.deepEqual(s.ran, [], '設定を読み終えるまでは流さない');
  loaded(newTerminal('b のコマンド'));
  await tick();
  assert.deepEqual(s.ran, ['b: b のコマンド']);
  keys.uninstall();
});

test('読み込みを待つ間に押したキーは押した順に全部流し、ほかのタスクへ移ったら捨てる', async () => {
  const { s, keys, switchTo, loaded } = setup();
  switchTo('b');
  press('t');
  press('t');
  loaded(newTerminal('b のコマンド'));
  await tick();
  assert.deepEqual(s.ran, ['b: b のコマンド', 'b: b のコマンド']);

  s.ran.length = 0;
  switchTo('c');
  press('t');
  switchTo('d'); // c の設定を読み終える前に d へ移った
  loaded(newTerminal('d のコマンド'));
  await tick();
  assert.deepEqual(s.ran, []);
  keys.uninstall();
});
