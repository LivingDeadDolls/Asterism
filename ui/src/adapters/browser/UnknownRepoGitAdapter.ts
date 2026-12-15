import type { RepoGitPort } from '../../ports/RepoGitPort';

/** ブラウザ版はフォルダを調べられないので「分からない」（印は出さない）。git init もできない。 */
export class UnknownRepoGitAdapter implements RepoGitPort {
  async isGit(): Promise<boolean | null> {
    return null;
  }

  async branch(): Promise<string | null> {
    return null;
  }

  async available(): Promise<boolean> {
    return false;
  }

  async init(): Promise<void> {
    throw new Error('ブラウザ版では git init できません');
  }
}
