// タブ（dockview の .dv-tab は role=tab）の中身に、WebKit が AXPress の押し先に選ぶ要素を置かないこと。
// WebKit は role=tab を押すと、子孫の native の button・select・input・contenteditable を探してそちらに click を送る
// （AccessibilityNodeObject::actionElement → nativeActionElement）。× を <button> にしていたので、読み上げでタブを押すと閉じた。
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const markup = (path: string) =>
  readFileSync(new URL(path, import.meta.url), 'utf8')
    .replace(/<script[\s\S]*?<\/script>/g, '')
    .replace(/<!--[\s\S]*?-->/g, '');

// タブの中に描くもの（ContextMenu は body に出すので入らない）
const inTab = ['./PanelTab.svelte', '../../components/icons/Icon.svelte', '../../components/icons/ProviderLogo.svelte'];

test('タブの中身に、AXPress の押し先になる native の要素が無い', () => {
  for (const f of inTab) assert.doesNotMatch(markup(f), /<(button|select|input|textarea)\b|contenteditable/, f);
});

// macOS の WebKit は role=tab の子を読み上げに出さない（canHaveChildren）ので、× が読み上げで独立して押せるのは直す前からできていない
test('× は名前付きのボタンで、キーでも押せる', () => {
  const tab = markup('./PanelTab.svelte');
  assert.match(tab, /role="button"\s+tabindex="0"/);
  assert.match(tab, /aria-label="\{name\} を閉じる"/);
  assert.match(tab, /onkeydown=/);
});
