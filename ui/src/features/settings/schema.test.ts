// 設定画面がすべての項目に入力欄を出せるか（kindOf が unknown を返さないか）を、実物のスキーマで確かめる
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { blankValue, childSchema, deref, enumOptions, kindOf, summaryOf, titleOf, type Schema } from './schema.ts';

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

// 設定画面は英語のキーを出さないので、名前の無い項目を足すと画面にキーが出てしまう
test('すべての設定項目（分類も）に日本語の名前（title）がある', () => {
  const missing: string[] = [];
  for (const [k, v] of Object.entries(root.properties ?? {})) if (!v.title) missing.push(k);
  for (const [name, d] of Object.entries(root.$defs ?? {})) for (const [k, v] of Object.entries(d.properties ?? {})) if (!v.title) missing.push(`${name}.${k}`);
  assert.deepEqual(missing, []);
});

test('参照先を引いても、項目の名前・説明・印は参照する側のものを使う', () => {
  const approval = deref(root.properties!.approval, root);
  assert.equal(approval.title, '承認');
  const mode = deref(approval.properties!.mode, root);
  assert.equal(mode.title, '承認の方法');
  assert.equal(mode['x-project'], true);
  assert.equal(titleOf(approval.properties!.mode, root, 'mode'), '承認の方法');
  assert.equal(titleOf({}, root, 'claude'), 'claude', '名前の無いもの（マップのキー）はキーのまま');
});

test('選択肢の名前は値の説明の最初の句で、説明の無い値は値のまま', () => {
  const mode = deref(deref(root.properties!.approval, root).properties!.mode, root);
  assert.deepEqual(enumOptions(mode)?.[0], { value: 'supervised', label: 'すべて確認する' });
  const cleanup = deref(deref(root.properties!.worktree, root).properties!.cleanup, root);
  assert.ok(enumOptions(cleanup)?.every((o) => !o.label.includes('（')));
});

test('下の画面へは、オブジェクトは項目、マップは値の形で進む', () => {
  const agents = root.properties!.agents;
  const profiles = childSchema(agents, root, 'profiles')!;
  assert.equal(kindOf(profiles, root), 'object-map');
  assert.equal(kindOf(childSchema(profiles, root, 'claude')!, root), 'object');
  assert.equal(childSchema(childSchema(agents, root, 'default')!, root, 'x'), null, '値を持つ項目の下には進めない');
  assert.equal(summaryOf('object-list', [1, 2]), '2 件');
  assert.equal(summaryOf('object-map', { claude: {}, codex: {} }), 'claude・codex');
});

test('足す項目の初めの形は、必須の項目を型に合う空の値で入れる（列挙は最初の値、配列は空）', () => {
  const at = (...keys: string[]) => keys.reduce((s, k) => deref(deref(s, root).properties![k], root), root);
  const hook = blankValue(deref(at('hooks', 'on'), root).items!, root) as Record<string, unknown>;
  assert.equal(typeof hook.event, 'string');
  assert.notEqual(hook.event, '', '列挙は空文字にしない');
  const rule = blankValue(deref(at('notifications', 'rules'), root).items!, root) as Record<string, unknown>;
  for (const v of Object.values(rule)) assert.notEqual(v, '', JSON.stringify(rule));
  const profile = blankValue(deref(at('terminal', 'profiles'), root).additionalProperties as Schema, root) as Record<string, unknown>;
  assert.equal(profile.command, '', 'マップの値も必須の項目を入れる');
});

test('項目は Rust の定義の順に並ぶ（asterism-config の serde_json の preserve_order）', () => {
  const profile = deref(childSchema(childSchema(root.properties!.agents, root, 'profiles')!, root, 'claude')!, root);
  const keys = Object.keys(profile.properties!);
  assert.ok(keys.indexOf('command') < keys.indexOf('args'), keys.join(','));
  assert.equal(Object.keys(deref(root.properties!.appearance, root).properties!)[0], 'theme');
});
