import type { Issue } from '../../domain/issue';
import type { RepoRef } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { IssuePort } from '../../ports/IssuePort';

/** 本物の Issue（core の forge.issues → gh。利用者の `gh auth login` の認証で GitHub から読む）。アプリで使う。 */
export class CoreIssueAdapter implements IssuePort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;

  constructor(core: CorePort) {
    this.core = core;
  }

  async list(repo: RepoRef): Promise<Issue[]> {
    if (!repo.root) throw new Error(`プロジェクト ${repo.name} のフォルダが分かりません`);
    return (await this.core.run('forge.issues', { path: repo.root })) as Issue[];
  }
}
