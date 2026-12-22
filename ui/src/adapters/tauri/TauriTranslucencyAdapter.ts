import { invoke } from '@tauri-apps/api/core';
import { Effect, EffectState, getCurrentWindow } from '@tauri-apps/api/window';
import { open } from '@tauri-apps/plugin-dialog';
import { BACKGROUND_EXTENSIONS, backgroundMime } from '../../domain/translucency';
import type { TranslucencyPort } from '../../ports/TranslucencyPort';

/** src-tauri/src/commands/background_import.rs・background_read.rs と、ウィンドウの effects（macOS の NSVisualEffectView） */
export class TauriTranslucencyAdapter implements TranslucencyPort {
  readonly available = true;

  setWindowEffect(on: boolean): Promise<void> {
    const w = getCurrentWindow();
    // サイドバーと同じすりガラス。ウィンドウが前に無いときも同じ見た目のままにする
    return on ? w.setEffects({ effects: [Effect.Sidebar], state: EffectState.Active }) : w.clearEffects();
  }

  async pickImage(): Promise<string | null> {
    const path = await open({ multiple: false, directory: false, title: '背景画像を選択', filters: [{ name: '画像', extensions: [...BACKGROUND_EXTENSIONS] }] });
    return typeof path === 'string' ? invoke<string>('background_import', { path }) : null;
  }

  async imageUrl(name: string): Promise<string | null> {
    try {
      const bytes = await invoke<ArrayBuffer>('background_read', { name });
      return URL.createObjectURL(new Blob([bytes], { type: backgroundMime(name) }));
    } catch (e) {
      console.warn(e);
      return null;
    }
  }
}
