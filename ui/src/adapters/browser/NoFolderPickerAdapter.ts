import type { FolderPickerPort } from '../../ports/FolderPickerPort';

/** ブラウザ版は OS のダイアログを開けない。 */
export class NoFolderPickerAdapter implements FolderPickerPort {
  readonly available = false;

  async pick(): Promise<string | null> {
    return null;
  }
}
