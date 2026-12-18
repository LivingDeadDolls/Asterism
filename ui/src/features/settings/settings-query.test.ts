import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import type { Layer } from '../../domain/config/snapshot.ts';
import type { Schema } from './schema.ts';
import { categoryHasMatch, fieldFilter, parseSettingsQuery } from './settings-query.ts';

const root = JSON.parse(readFileSync(new URL('../../domain/config/schema.json', import.meta.url), 'utf8')) as Schema;
const provenance: Record<string, Layer> = { 'terminal.font_size': 'repo', 'terminal.scrollback': 'default', 'layout.sidebar.width': 'global' };

test('@modified と @layer: を取り出し、残りを文字の検索にする', () => {
  assert.deepEqual(parseSettingsQuery('  Font @modified  @layer:repo '), { text: 'font', modified: true, layer: 'repo' });
  assert.deepEqual(parseSettingsQuery('@layer:nope x'), { text: '@layer:nope x', modified: false, layer: null }, '知らない階層は文字のまま');
});

test('文字は項目の名前・説明（下の項目も）で探す', () => {
  const show = fieldFilter(root, 'layout', parseSettingsQuery('width'), provenance);
  assert.ok(show('sidebar'), 'layout.sidebar.width の名前');
  assert.ok(!show('presets'));
  assert.ok(fieldFilter(root, 'terminal', parseSettingsQuery('terminal'), provenance)('scrollback'), '分類の名前に当たれば全部出す');
});

test('@modified は既定から変えた項目、@layer: はその階層で決めた項目だけ', () => {
  const modified = fieldFilter(root, 'terminal', parseSettingsQuery('@modified'), provenance);
  assert.deepEqual(['font_size', 'scrollback', 'tab_title'].filter(modified), ['font_size']);
  assert.ok(fieldFilter(root, 'layout', parseSettingsQuery('@layer:global'), provenance)('sidebar'));
  assert.ok(!fieldFilter(root, 'terminal', parseSettingsQuery('@layer:global'), provenance)('font_size'));
  assert.ok(categoryHasMatch(root, 'layout', parseSettingsQuery('@modified'), provenance));
  assert.ok(!categoryHasMatch(root, 'diff', parseSettingsQuery('@modified'), provenance));
});

test('プロジェクトの分類は、一緒に出す worktree の項目でも当たる', () => {
  assert.ok(categoryHasMatch(root, 'project', parseSettingsQuery('branch_template'), provenance));
  assert.ok(categoryHasMatch(root, 'project', parseSettingsQuery('@layer:repo'), { 'worktree.root': 'repo' }));
  assert.ok(!categoryHasMatch(root, 'project', parseSettingsQuery('@layer:repo'), { 'worktree.copy': 'repo' }), '並べていない worktree の項目では当たらない');
});
