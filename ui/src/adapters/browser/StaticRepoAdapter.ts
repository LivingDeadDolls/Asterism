import type { RepoRef } from '../../domain/task';
import type { RepoPort } from '../../ports/RepoPort';

export class StaticRepoAdapter implements RepoPort {
  async list(): Promise<RepoRef[]> {
    return [{ name: 'web-app' }, { name: 'cli-tool' }];
  }
}
