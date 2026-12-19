import assert from 'node:assert/strict';
import { test } from 'node:test';
import { choiceRows, moveChoice, toggleChoice } from './choice-list.ts';

const options = [
  { value: 'issue', label: 'Issue' },
  { value: 'branch', label: 'ブランチ' },
  { value: 'pr', label: 'PR' },
];

test('順番に意味がある欄は、オンの値を保存した順に、続けてオフの値を選択肢の順に並べる', () => {
  const rows = choiceRows(['pr', 'issue'], options, true);
  assert.deepEqual(
    rows.map((r) => [r.label, r.on, r.first, r.last]),
    [
      ['PR', true, true, false],
      ['Issue', true, false, true],
      ['ブランチ', false, false, false],
    ],
  );
});

test('順番に意味が無い欄は選択肢の順のまま', () => {
  assert.deepEqual(
    choiceRows(['pr', 'issue'], options, false).map((r) => [r.value, r.on]),
    [
      ['issue', true],
      ['branch', false],
      ['pr', true],
    ],
  );
});

test('オンにした値は末尾に足し、オフにした値だけを除く', () => {
  assert.deepEqual(toggleChoice(['pr', 'issue'], 'branch', true), ['pr', 'issue', 'branch']);
  assert.deepEqual(toggleChoice(['pr', 'issue', 'branch'], 'issue', false), ['pr', 'branch']);
});

test('前後と入れ替え、端では動かさない', () => {
  assert.deepEqual(moveChoice(['pr', 'issue', 'branch'], 'issue', -1), ['issue', 'pr', 'branch']);
  assert.deepEqual(moveChoice(['pr', 'issue', 'branch'], 'issue', 1), ['pr', 'branch', 'issue']);
  assert.deepEqual(moveChoice(['pr', 'issue'], 'pr', -1), ['pr', 'issue']);
});
