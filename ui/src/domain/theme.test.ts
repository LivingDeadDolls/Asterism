import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import type { ResolvedConfig } from './config/snapshot.ts';
import { themeColors, type ThemeFile } from './theme.ts';

const defaults = JSON.parse(readFileSync(new URL('./config/defaults.json', import.meta.url), 'utf8')) as ResolvedConfig;
const appearance = (over: Partial<ResolvedConfig['appearance']>) => ({ ...defaults.appearance, ...over });
const themes: ThemeFile[] = [
  { id: 'sol', mode: 'dark', colors: { '--background': '#002b36', '--panel': '#073642', 'not-a-var': 'x' } },
  { id: 'paper', colors: { '--background': '#fff' } },
];

test('テーマ → テーマごとの上書き → appearance.colors の順に重ね、-- で始まるものだけ', () => {
  const r = themeColors(
    appearance({ color_theme: 'sol', theme: 'light', theme_overrides: { sol: { colors: { '--panel': '#111' } }, paper: { colors: { '--x': '1' } } }, colors: { '--background': '#000' } }),
    themes,
    false,
  );
  assert.deepEqual(r, { mode: 'dark', colors: { '--background': '#000', '--panel': '#111' } }, 'テーマの明暗が appearance.theme より強い');
});

test('明暗を書かないテーマと、見つからないテーマは appearance.theme に従う', () => {
  assert.equal(themeColors(appearance({ color_theme: 'paper', theme: 'system' }), themes, true).mode, 'dark');
  assert.deepEqual(themeColors(appearance({ color_theme: 'nope', colors: { '--a': '1' } }), themes, false), { mode: 'light', colors: { '--a': '1' } });
  assert.deepEqual(themeColors(appearance({}), themes, false).colors, {}, 'テーマを選ばなければ組み込みのまま');
});
