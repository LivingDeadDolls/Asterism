import assert from 'node:assert/strict';
import test from 'node:test';
import { flattenConfig } from './flatten-config.ts';
import { evalWhen } from './when.ts';

test('設定を config. のキーに平らにし、when 式から引ける', () => {
  const ctx = flattenConfig({ appearance: { theme: 'dark', font_size: 13 }, terminal: { profiles: ['zsh', 'bash'] }, x: null });
  assert.deepEqual(ctx, {
    'config.appearance.theme': 'dark',
    'config.appearance.font_size': 13,
    'config.terminal.profiles': ['zsh', 'bash'],
  });
  assert.equal(evalWhen('config.appearance.theme == dark && config.appearance.font_size > 12', ctx), true);
});
