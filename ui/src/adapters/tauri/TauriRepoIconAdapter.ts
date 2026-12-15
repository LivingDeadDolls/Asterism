import { invoke } from '@tauri-apps/api/core';
import type { RepoRef } from '../../domain/task';
import type { RepoIconPort } from '../../ports/RepoIconPort';

export class TauriRepoIconAdapter implements RepoIconPort {
  icon(repo: RepoRef): Promise<string | null> {
    return invoke('repo_icon', { ctx: { repoRoot: repo.root, repoName: repo.name } });
  }
}
