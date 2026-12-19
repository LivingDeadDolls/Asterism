import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { itemTitle } from './list-item-title.ts';
import { deref, type Schema } from './schema.ts';

const root: Schema = JSON.parse(readFileSync(new URL('../../domain/config/schema.json', import.meta.url), 'utf8'));
const itemOf = (category: string, key: string) =>
  deref(deref(deref(root.properties?.[category], root).properties?.[key], root).items, root);
const titles: Record<string, string> = { 'terminal.new': '新しいターミナル' };
const title = (entry: Record<string, unknown>, item: Schema) => itemTitle(entry, item, root, '一覧 1', (id) => titles[id]);

test('一覧の見出しは、名前・コマンドの名前・イベントの名前の順で決める', () => {
  const rule = itemOf('notifications', 'rules');
  assert.equal(title({ event: 'approval_requested' }, rule), '承認待ちになったとき');
  const schedule = itemOf('schedules', 'list');
  assert.equal(title({ id: 'daily', name: '毎朝の確認' }, schedule), '毎朝の確認');
  assert.equal(title({ id: 'daily', name: '' }, schedule), 'daily');
  assert.equal(title({ command: 'terminal.new', label: '' }, {}), '新しいターミナル');
  assert.equal(title({ command: 'unknown.id' }, {}), 'unknown.id');
  assert.equal(title({ command: '-' }, {}), '区切り線');
  assert.equal(title({ command: '' }, {}), '一覧 1');
});
