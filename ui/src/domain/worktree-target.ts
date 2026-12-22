import type { Task, TaskLaunch } from './task.ts';

/** ワークツリーを持つタスクなら、その作成の条件。プロジェクトそのもの・git なしのプロジェクト・場所を決めずに作ったタスク（デモの固定データなど）は null。 */
export function worktreeLaunch(task: Task): TaskLaunch | null {
  const l = task.launch;
  return task.kind !== 'repo' && task.repo.git !== false && l?.branch && l.worktreeName && l.location ? l : null;
}

/** ワークツリーのフォルダ（場所の下のワークツリー名）。 */
export const worktreePath = (location: string, name: string) => `${location.replace(/\/+$/, '')}/${name}`;
