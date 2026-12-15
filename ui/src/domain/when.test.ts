import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { evalWhen, whenError, type WhenContext } from './when.ts';

// Rust の評価器と共有の期待値
const cases = JSON.parse(
  readFileSync(new URL('../../../crates/asterism-command/tests/when-cases.json', import.meta.url), 'utf8'),
) as {
  context: WhenContext;
  cases: { expr: string; expected: boolean }[];
  objectCases: { context: WhenContext; expr: string; expected: boolean }[];
  errors: string[];
};

test('共有の期待値どおりに評価する', () => {
  for (const c of cases.cases) {
    assert.equal(whenError(c.expr), null, `\`${c.expr}\` を読めない`);
    assert.equal(evalWhen(c.expr, cases.context), c.expected, `\`${c.expr}\``);
  }
  for (const c of cases.objectCases) assert.equal(evalWhen(c.expr, c.context), c.expected, `\`${c.expr}\``);
});

test('共有の構文の誤りを拒み、評価では偽にする', () => {
  for (const expr of cases.errors) {
    assert.notEqual(whenError(expr), null, `\`${expr}\` は構文の誤りになるはず`);
    assert.equal(evalWhen(expr, { approvalPending: true }), false);
  }
});
