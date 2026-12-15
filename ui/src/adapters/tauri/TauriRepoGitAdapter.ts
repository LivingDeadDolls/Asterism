import { invoke } from '@tauri-apps/api/core';
import type { RepoGitPort } from '../../ports/RepoGitPort';

/** src-tauri/src/commands/repo_is_git.rs（git rev-parse --is-inside-work-tree）。 */
export class TauriRepoGitAdapter implements RepoGitPort {
  isGit(root: string): Promise<boolean | null> {
    return invoke('repo_is_git', { root });
  }
}
