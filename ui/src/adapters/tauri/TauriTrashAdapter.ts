import { invoke } from '@tauri-apps/api/core';
import type { TrashPort } from '../../ports/TrashPort';

/** src-tauri/src/commands/project_trash.rs（消してよいパスかは Rust 側で確かめる）。 */
export class TauriTrashAdapter implements TrashPort {
  readonly available = true;

  trash(path: string): Promise<void> {
    return invoke('project_trash', { path });
  }
}
