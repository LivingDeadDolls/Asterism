import { invoke } from '@tauri-apps/api/core';
import type { RepoRef } from '../../domain/task';
import type { RepoPort } from '../../ports/RepoPort';

/** モック用。~/.asterism/demo/ のデモリポジトリを返す。 */
export class TauriDemoRepoAdapter implements RepoPort {
  list(): Promise<RepoRef[]> {
    return invoke('demo_repos');
  }
}
