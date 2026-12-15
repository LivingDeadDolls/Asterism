import { open } from '@tauri-apps/plugin-dialog';
import type { FolderPickerPort } from '../../ports/FolderPickerPort';

/** macOS のフォルダ選択ダイアログ（tauri-plugin-dialog）。 */
export class TauriFolderPickerAdapter implements FolderPickerPort {
  readonly available = true;

  async pick(defaultPath?: string): Promise<string | null> {
    // ~ はダイアログが解釈しないので、初期位置には使わない
    const start = defaultPath && !defaultPath.startsWith('~') ? defaultPath : undefined;
    const picked = await open({ directory: true, multiple: false, defaultPath: start, title: 'ワークツリーの場所' });
    return typeof picked === 'string' ? picked : null;
  }
}
