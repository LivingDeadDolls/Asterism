import { CODEX_HOOKS, setCodexHookTrust } from '../domain/agent-command-line';
import type { CodexHookTrustPort } from '../ports/CodexHookTrustPort';

/**
 * 起動時に、Codex に渡すフックの信頼の印を Codex 自身に出させ、これから作るコマンド行に使う。
 * 受け取る前に起動した Codex には印を渡さない（待たない。利用者が Codex で 1 回確認する）。
 * shortcut: 開いている間に Codex を入れ替えても、前の版の印のまま。困る声があれば、起動のたびに版を確かめる
 */
export async function loadCodexHookTrust(port: CodexHookTrustPort): Promise<void> {
  try {
    setCodexHookTrust(await port.trust(CODEX_HOOKS));
  } catch (e) {
    console.warn('Codex のフックの信頼の印を出せません', e);
  }
}
