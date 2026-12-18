import type { TrashPort } from '../../ports/TrashPort';

/** ブラウザ版はフォルダ・ファイルを消せない。 */
export class NoTrashAdapter implements TrashPort {
  readonly available = false;

  async trash(): Promise<void> {
    throw new Error('ブラウザ版ではフォルダ・ファイルを削除できません');
  }
}
