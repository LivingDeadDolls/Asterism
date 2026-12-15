import { invoke } from '@tauri-apps/api/core';
import type { RepoGitPort } from '../../ports/RepoGitPort';

/** src-tauri/src/commands/repo_is_git.rs / repo_git_init.rs / git_available.rs */
export class TauriRepoGitAdapter implements RepoGitPort {
  isGit(root: string): Promise<boolean | null> {
    return invoke('repo_is_git', { root });
  }

  branch(root: string): Promise<string | null> {
    return invoke('repo_branch', { root });
  }

  available(): Promise<boolean> {
    return invoke('git_available');
  }

  init(root: string): Promise<void> {
    return invoke('repo_git_init', { root });
  }
}
