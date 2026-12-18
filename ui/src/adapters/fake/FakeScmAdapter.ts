import { isAddedFile } from '../../domain/diff.ts';
import type { PullRequest } from '../../domain/pr';
import type { CiCheck, ScmStatus } from '../../domain/scm';
import type { Task } from '../../domain/task';
import type { ScmPort } from '../../ports/ScmPort';
import { DIFFS_BY_SLUG } from './diffs.ts';

/** Diff の固定データから、それらしい git の状態を作る。 */
export class FakeScmAdapter implements ScmPort {
  async status(task: Task): Promise<ScmStatus> {
    const diffs = DIFFS_BY_SLUG[task.slug] ?? [];
    return {
      branch: `asterism/${task.slug}`,
      base: 'origin/main',
      ahead: diffs.length ? 1 : 0,
      behind: task.slug === 'bump-deps' ? 3 : 0,
      changes: diffs.map((d, i) => ({
        path: d.path,
        kind: isAddedFile(d) ? 'A' : 'M',
        staged: i % 2 === 1,
      })),
      commits: diffs.length ? [{ hash: 'a1b2c3d', subject: `${task.title}（途中）` }] : [],
    };
  }

  async commit(): Promise<string> {
    throw new Error('見本のタスクにはワークツリーが無いので、コミットできません');
  }

  async stage(): Promise<void> {
    throw new Error('見本のタスクにはワークツリーが無いので、ステージできません');
  }

  async checks(): Promise<CiCheck[]> {
    return [];
  }

  async push(): Promise<void> {
    throw new Error('見本のタスクにはワークツリーが無いので、push できません');
  }

  async pr(): Promise<PullRequest | null> {
    return null;
  }

  async createPr(): Promise<PullRequest> {
    throw new Error('見本のタスクにはワークツリーが無いので、PR を作れません');
  }
}
