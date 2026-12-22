import type { Task, TaskLaunch } from './task.ts';

/** ワークツリーを持つタスクなら、その作成の条件。プロジェクトそのもの・git なしのプロジェクト・場所を決めずに作ったタスク（デモの固定データなど）は null。 */
export function worktreeLaunch(task: Task): TaskLaunch | null {
  const l = task.launch;
  return task.kind !== 'repo' && task.repo.git !== false && l?.branch && l.worktreeName && l.location ? l : null;
}

/**
 * ワークツリー名にできない理由（できれば null）。名前は場所の下の 1 つのフォルダにする（`../x` で場所の外に作らない）。
 * core の worktree.create はパスしか受け取らないので、`..` だけを断る。/ はここで断る
 */
export function worktreeNameError(name: string): string | null {
  if (/[/\\]/.test(name)) return 'ワークツリー名に / は使えません';
  if (name === '.' || name === '..') return 'ワークツリー名に . や .. は使えません';
  return null;
}

/** ワークツリーのフォルダ（場所の下のワークツリー名）。 */
export const worktreePath = (location: string, name: string) => `${location.replace(/\/+$/, '')}/${name}`;
