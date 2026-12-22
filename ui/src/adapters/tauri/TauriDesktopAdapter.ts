import { invoke } from '@tauri-apps/api/core';
import type { DesktopPort } from '../../ports/DesktopPort';

/** src-tauri の open_url・paste_image_save（URL と画像の種類の検査は Rust 側）。画像はバイト列のまま送る。 */
export class TauriDesktopAdapter implements DesktopPort {
  openUrl(url: string): Promise<void> {
    return invoke('open_url', { url });
  }

  saveImage(bytes: ArrayBuffer, mime: string): Promise<string | null> {
    return invoke('paste_image_save', bytes, { headers: { 'x-mime': mime } });
  }
}
