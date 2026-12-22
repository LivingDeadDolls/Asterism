import { invoke } from '@tauri-apps/api/core';
import type { CodexHookTrustPort } from '../../ports/CodexHookTrustPort';

/** src-tauri/src/commands/codex_hook_trust.rs */
export class TauriCodexHookTrustAdapter implements CodexHookTrustPort {
  trust(hooks: string): Promise<string | null> {
    return invoke('codex_hook_trust', { hooks });
  }
}
