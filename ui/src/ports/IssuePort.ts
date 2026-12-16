import type { ImportedIssue } from '../domain/issue-import';
import type { RepoRef } from '../domain/task';

/** GitHub の Issue。 */
export interface IssuePort {
  /** Issue を 1 件読む（URL か番号。番号はプロジェクトの git の origin のリポジトリ）。見つからない・PR などは理由を投げる */
  get(repo: RepoRef, ref: string): Promise<ImportedIssue>;
}
