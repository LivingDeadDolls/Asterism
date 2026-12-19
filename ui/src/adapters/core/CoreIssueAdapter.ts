import type { ImportedIssue } from '../../domain/issue-import';
import type { RepoRef } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { IssuePort } from '../../ports/IssuePort';

/** 本物の Issue（core の forge.issue → gh。利用者の `gh auth login` の認証で GitHub から読む）。アプリで使う。 */
export class CoreIssueAdapter implements IssuePort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;

  constructor(core: CorePort) {
    this.core = core;
  }

  async get(repo: RepoRef, ref: string, issueRepo?: string | null): Promise<ImportedIssue> {
    if (!repo.root) throw new Error(`プロジェクト ${repo.name} のフォルダが見つかりません`);
    return (await this.core.run('forge.issue', { path: repo.root, ref, ...(issueRepo ? { issueRepo } : {}) })) as ImportedIssue;
  }
}
