import { invoke } from '@tauri-apps/api/core';
import type { ThemeFile } from '../../domain/theme';
import type { ThemePort } from '../../ports/ThemePort';

export class TauriThemeAdapter implements ThemePort {
  list(): Promise<ThemeFile[]> {
    return invoke('themes_list');
  }

  customCss(path: string): Promise<string | null> {
    return invoke('custom_css_read', { path });
  }
}
