import type { TrashPort } from '../../ports/TrashPort';

/** ブラウザ版はフォルダを消せない。 */
export class NoTrashAdapter implements TrashPort {
  readonly available = false;

  async trash(): Promise<void> {
    throw new Error('ブラウザ版ではフォルダを削除できません');
  }
}
