import type { RepoGitPort } from '../../ports/RepoGitPort';

/** ブラウザ版はフォルダを調べられないので「分からない」（印は出さない）。 */
export class UnknownRepoGitAdapter implements RepoGitPort {
  async isGit(): Promise<boolean | null> {
    return null;
  }
}
