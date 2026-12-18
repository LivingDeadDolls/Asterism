import { invoke } from '@tauri-apps/api/core';
import type { UpdatePort } from '../../ports/UpdatePort';

/** src-tauri/src/commands/update.rs */
export class TauriUpdateAdapter implements UpdatePort {
  check() {
    return invoke<Awaited<ReturnType<UpdatePort['check']>>>('update_check');
  }

  install(): Promise<void> {
    return invoke('update_install');
  }
}
