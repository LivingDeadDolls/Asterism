import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LayoutGate } from './layout-gate.ts';

const tick = () => new Promise((r) => setTimeout(r));

test('配置が出ているタスクなら、タブを足す操作をすぐ流す', () => {
  const gate = new LayoutGate();
  gate.show('web-app/a');
  const ran: string[] = [];
  assert.equal(gate.run('web-app/a', () => (ran.push('a'), 'id')), 'id');
  assert.deepEqual(ran, ['a']);
});

test('タスクを切り替えた直後（切り替え先の配置がまだ）の操作は、切り替え先の配置を出してから流す', async () => {
  const gate = new LayoutGate();
  gate.show('web-app/a');
  gate.show(null); // 切り替え先の設定を読んでいる間は配置を外す
  // ここで開くと、表示中の設定（前のタスク a のもの）でターミナルを開いていた
  let profileAtRun: string | null = null;
  let profile = 'a のプロファイル';
  gate.run('web-app/b', () => (profileAtRun = profile));
  await tick();
  assert.equal(profileAtRun, null, '配置を出すまでは流さない');
  profile = 'b のプロファイル'; // b の設定を読み終えた
  gate.show('web-app/b');
  await tick();
  assert.equal(profileAtRun, 'b のプロファイル');
});

test('後回しの操作は頼まれた順に全部流し、ほかのタスクの配置を出したら捨てる', async () => {
  const gate = new LayoutGate();
  const ran: string[] = [];
  gate.run('web-app/b', () => ran.push('b1'));
  gate.run('web-app/b', () => ran.push('b2'));
  gate.show('web-app/b');
  await tick();
  assert.deepEqual(ran, ['b1', 'b2']);

  ran.length = 0;
  gate.show(null);
  gate.run('web-app/b', () => ran.push('b3'));
  gate.show('web-app/c');
  gate.show('web-app/b');
  await tick();
  assert.deepEqual(ran, []);
  gate.run('web-app/b', () => ran.push('b4'));
  assert.deepEqual(ran, ['b4']);
});

test('後回しにしたときは later を流す（設定から作ったコマンドは、切り替え先の設定で登録し直したものを呼び直す）', async () => {
  const gate = new LayoutGate();
  const ran: string[] = [];
  gate.run('web-app/b', () => ran.push('a の定義'), () => ran.push('呼び直し'));
  gate.show('web-app/b');
  await tick();
  assert.deepEqual(ran, ['呼び直し']);
});
