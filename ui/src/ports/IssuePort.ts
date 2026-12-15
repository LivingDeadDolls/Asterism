import type { Issue } from '../domain/issue';
import type { RepoRef } from '../domain/task';

/** リポジトリの開いている Issue。 */
export interface IssuePort {
  list(repo: RepoRef): Promise<Issue[]>;
}
