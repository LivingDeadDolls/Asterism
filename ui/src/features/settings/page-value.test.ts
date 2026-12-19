import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ScopedRule } from '../../domain/config/snapshot';
import { toTomlText } from '../../domain/toml-text.ts';
import { pageValue } from './page-value.ts';

const rules: ScopedRule[] = [
  { layer: 'global', index: 0, rule: { action: 'deny', agent: '*', command: 'rm *' } },
  { layer: 'repo', index: 0, rule: { action: 'allow', agent: '*', command: 'ls' } },
];

test('承認の画面の TOML には、階層ごとに持っている承認ルールも入れる', () => {
  const text = toTomlText(['approval'], pageValue(['approval'], { mode: 'supervised', rules: [] }, rules));
  assert.match(text, /\[\[approval\.rules\]\]\naction = "deny"\nagent = "\*"\ncommand = "rm \*"/);
  assert.match(text, /command = "ls"/);
  assert.deepEqual(pageValue(['approval', 'rules'], [], rules), rules.map((r) => r.rule));
});

test('ほかの画面の値はそのまま', () => {
  const v = { font_size: 12 };
  assert.equal(pageValue(['terminal'], v, rules), v);
  assert.equal(pageValue(['approval', 'mode'], 'supervised', rules), 'supervised');
});
