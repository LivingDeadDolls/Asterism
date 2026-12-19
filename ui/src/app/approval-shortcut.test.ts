// node --test で実行する（Node の型除去で TS のまま動かす）
import assert from 'node:assert/strict';
import { test } from 'node:test';
import defaults from '../domain/config/defaults.json' with { type: 'json' };
import type { Keybinding } from '../domain/config/types.gen';
import { APPROVAL_WHEN } from '../domain/approval.ts';
import { resolveKey } from '../domain/keybinding.ts';
import { paletteEntries } from '../domain/palette.ts';
import { evalWhen, type WhenContext } from '../domain/when.ts';

const bindings = defaults.keybindings.bindings as Keybinding[];
// 開いているタスクの承認待ちのカードが見えていて、フォーカスがそのカードのある Chat パネルの中（入力欄・ダイアログではない）にあるとき
const viewing: WhenContext = { approvalPending: true, approvalVisible: true, approvalChatFocus: true, inputFocus: false, dialogOpen: false };
// カードは見えているが、フォーカスがサイドバーやソース管理のボタン、または body にある
const elsewhere: WhenContext = { ...viewing, approvalChatFocus: false };
// Chat が裏のタブにある（Diff やターミナルが前）
const hidden: WhenContext = { ...viewing, approvalVisible: false, approvalChatFocus: false };
// コミットのメッセージ欄・Chat の入力欄・ターミナル
const typing: WhenContext = { ...viewing, inputFocus: true };
// 新しいタスクのダイアログなど
const inDialog: WhenContext = { ...viewing, dialogOpen: true };

test('既定の ⌘⏎・⌘⌫ は、承認のカードを見ているときだけ承認に答える', () => {
  assert.deepEqual(resolveKey(bindings, [], 'cmd+enter', viewing), { kind: 'run', command: 'approval.allow', args: {} });
  assert.deepEqual(resolveKey(bindings, [], 'cmd+backspace', viewing), { kind: 'run', command: 'approval.deny', args: {} });
  for (const ctx of [typing, inDialog, hidden, { ...viewing, approvalPending: false }]) {
    assert.deepEqual(resolveKey(bindings, [], 'cmd+enter', ctx), { kind: 'none' });
    assert.deepEqual(resolveKey(bindings, [], 'cmd+backspace', ctx), { kind: 'none' });
  }
});

test('フォーカスが承認のカードのある Chat パネルの外にあるときは、⌘⏎・⌘⌫ で答えない', () => {
  assert.equal(evalWhen(APPROVAL_WHEN, elsewhere), false);
  assert.deepEqual(resolveKey(bindings, [], 'cmd+enter', elsewhere), { kind: 'none' });
  assert.deepEqual(resolveKey(bindings, [], 'cmd+backspace', elsewhere), { kind: 'none' });
});

test('カードと同じ Chat パネルの入力欄が空なら、そこにフォーカスがあっても ⌘⏎・⌘⌫ で承認に答える', () => {
  // 入力欄が空なら Composer の submit は何もしない（文字があれば approvalComposerFocus が false で、⌘⏎ は送信だけ）
  const emptyComposer: WhenContext = { ...typing, approvalComposerFocus: true };
  assert.deepEqual(resolveKey(bindings, [], 'cmd+enter', emptyComposer), { kind: 'run', command: 'approval.allow', args: {} });
  assert.deepEqual(resolveKey(bindings, [], 'cmd+backspace', emptyComposer), { kind: 'run', command: 'approval.deny', args: {} });
  assert.equal(evalWhen(APPROVAL_WHEN, emptyComposer), true);
  for (const ctx of [typing, { ...emptyComposer, dialogOpen: true }, { ...emptyComposer, approvalVisible: false, approvalChatFocus: false, approvalComposerFocus: false }]) {
    assert.equal(evalWhen(APPROVAL_WHEN, ctx), false);
    assert.deepEqual(resolveKey(bindings, [], 'cmd+enter', ctx), { kind: 'none' });
  }
});

test('利用者が自分で割り当てたキー（when なし）も、入力欄とダイアログでは承認に答えない', () => {
  // キーから呼ぶときは、割り当ての when の後にコマンドの when も見る（CommandRegistry.run の checkWhen）。
  // 承認のカードのボタンは when を見ずに呼ぶので、入力欄にフォーカスがあっても押せる
  const own: Keybinding[] = [{ key: 'cmd+y', command: 'approval.allow' }];
  for (const ctx of [typing, inDialog, hidden, elsewhere]) {
    assert.equal(resolveKey(own, [], 'cmd+y', ctx).kind, 'run');
    assert.equal(evalWhen(APPROVAL_WHEN, ctx), false);
  }
  assert.equal(evalWhen(APPROVAL_WHEN, viewing), true);
});

test('パレットは開いた瞬間の文脈で出す: 入力欄やダイアログから開いたときは承認のコマンドを出さない', () => {
  const cmds = [{ id: 'approval.allow', title: '許可', when: APPROVAL_WHEN }];
  const opts = { hasActiveTask: true, bindings };
  assert.deepEqual(paletteEntries(cmds, viewing, opts).map((e) => e.id), ['approval.allow']);
  assert.deepEqual(paletteEntries(cmds, typing, opts), []);
  assert.deepEqual(paletteEntries(cmds, inDialog, opts), []);
  assert.deepEqual(paletteEntries(cmds, hidden, opts), []);
  assert.deepEqual(paletteEntries(cmds, elsewhere, opts), []);
});
