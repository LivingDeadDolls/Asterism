import { invoke } from '@tauri-apps/api/core';
import type { PreviewPort } from '../../ports/PreviewPort';

/** 子 WebView の Preview（src-tauri の preview_show・preview_hide・preview_close）。開ける URL は Rust の側でも絞る。 */
export class TauriPreviewAdapter implements PreviewPort {
  readonly available = true;

  async show(label: string, url: string, rect: { x: number; y: number; width: number; height: number }, navigate = false): Promise<void> {
    await invoke('preview_show', { label, url, ...rect, navigate });
  }

  async hide(label: string): Promise<void> {
    await invoke('preview_hide', { label });
  }

  async close(label: string): Promise<void> {
    await invoke('preview_close', { label });
  }
}
