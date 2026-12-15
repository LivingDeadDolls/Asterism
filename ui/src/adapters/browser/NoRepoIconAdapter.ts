import type { RepoIconPort } from '../../ports/RepoIconPort';

/** ブラウザ版はリポジトリのファイルを読めないので、アイコンなし。 */
export class NoRepoIconAdapter implements RepoIconPort {
  async icon(): Promise<string | null> {
    return null;
  }
}
