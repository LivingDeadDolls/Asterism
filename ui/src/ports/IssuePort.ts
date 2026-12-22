import type { ImportedIssue } from '../domain/issue-import';
import type { RepoRef } from '../domain/task';

/** GitHub の Issue。 */
export interface IssuePort {
  /**
   * Issue を 1 件読む（URL か番号）。番号は issueRepo（設定 project.issue_repo）、無ければプロジェクトの git の origin のリポジトリから。
   * 見つからない・PR などは理由を投げる
   */
  get(repo: RepoRef, ref: string, issueRepo?: string | null): Promise<ImportedIssue>;
}
