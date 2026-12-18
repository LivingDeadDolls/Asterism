import assert from 'node:assert/strict';
import test from 'node:test';
import { BrowserDesktopAdapter } from './BrowserDesktopAdapter.ts';

test('http・https でない URL は、アプリと同じく断る', async () => {
  for (const url of ['file:///etc/hosts', 'javascript:alert(1)', 'vscode://x']) await assert.rejects(new BrowserDesktopAdapter().openUrl(url), /http・https/, url);
});
