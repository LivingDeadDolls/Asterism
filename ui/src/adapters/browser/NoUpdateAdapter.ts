import type { UpdatePort } from '../../ports/UpdatePort';

/** ブラウザ版: 入れ替えるアプリが無いので、更新は確かめない。 */
export class NoUpdateAdapter implements UpdatePort {
  async check() {
    return { enabled: false, update: null };
  }

  async install(): Promise<void> {
    throw new Error('ブラウザ版ではアップデートできません');
  }
}
