// 設定に分類を足したときに、左列のどのグループにも入っていない（画面から開けない）ことを防ぐ
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { CATEGORY_GROUPS, CATEGORY_ICONS, UI_CATEGORIES } from './category-groups.ts';

test('スキーマのすべての分類（と画面だけの分類）が、ちょうど 1 つのグループに入っている', () => {
  const schema = JSON.parse(readFileSync(new URL('../../domain/config/schema.json', import.meta.url), 'utf8'));
  const inGroups = CATEGORY_GROUPS.flatMap((g) => g.categories);
  assert.deepEqual([...inGroups].sort(), [...Object.keys(schema.properties), ...Object.keys(UI_CATEGORIES)].sort());
  assert.equal(new Set(inGroups).size, inGroups.length);
  assert.deepEqual(inGroups.filter((c) => !CATEGORY_ICONS[c]), [], 'どの分類にもアイコンがある');
});
