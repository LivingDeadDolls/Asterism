// 設定画面がすべての項目に入力欄を出せるか（kindOf が unknown を返さないか）を、実物のスキーマで確かめる
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { deref, enumOptions, kindOf, type Schema } from './schema.ts';

const root: Schema = JSON.parse(readFileSync(new URL('../../domain/config/schema.json', import.meta.url), 'utf8'));

function walk(s: Schema, path: string, out: string[]) {
  const kind = kindOf(s, root);
  const d = deref(s, root);
  if (kind === 'unknown') out.push(path);
  if (kind === 'object') for (const [k, v] of Object.entries(d.properties ?? {})) walk(v, `${path}.${k}`, out);
  if (kind === 'object-map') walk(d.additionalProperties as Schema, `${path}.*`, out);
  if (kind === 'object-list') walk(d.items!, `${path}[]`, out);
}

test('すべての設定項目に入力欄の種類がある', () => {
  const unknown: string[] = [];
  for (const [k, v] of Object.entries(root.properties ?? {})) walk(v, k, unknown);
  assert.deepEqual(unknown, []);
});

test('説明が一部の値にしかない enum も選択肢になる', () => {
  const cleanup = deref(deref(root.properties!.worktree, root).properties!.cleanup, root);
  assert.deepEqual(enumOptions(cleanup)?.map((o) => o.value).sort(), ['ask', 'auto', 'never']);
});
