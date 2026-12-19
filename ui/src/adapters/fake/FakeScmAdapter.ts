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
      // ベースに遅れている見本は、取り込みの rebase が衝突で止まっている形にする（衝突の表示の見本）
      ...(task.slug === 'bump-deps'
        ? { operation: 'rebase' as const, conflicts: [{ path: 'pnpm-lock.yaml', ours: true, theirs: true }, { path: 'old-config.js', ours: false, theirs: true }] }
        : {}),
    };
  }

  async commit(): Promise<string> {
    throw new Error('サンプルのタスクにはワークツリーがないため、コミットできません');
  }

  async stage(): Promise<void> {
    throw new Error('サンプルのタスクにはワークツリーがないため、ステージできません');
  }

  async commitMessage(): Promise<string> {
    throw new Error('サンプルのタスクにはワークツリーがないため、メッセージを生成できません');
  }

  async resolve(): Promise<void> {
    throw new Error('サンプルのタスクにはワークツリーがないため、競合を解決できません');
  }

  async finishOperation(): Promise<void> {
    throw new Error('サンプルのタスクにはワークツリーがないため、途中の操作を完了できません');
  }

  async checks(): Promise<CiCheck[]> {
    return [];
  }

  async push(): Promise<void> {
    throw new Error('サンプルのタスクにはワークツリーがないため、push できません');
  }

  async pr(): Promise<PullRequest | null> {
    return null;
  }

  async createPr(): Promise<PullRequest> {
    throw new Error('サンプルのタスクにはワークツリーがないため、PR を作成できません');
  }
}
