import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import { worktreeLaunch } from '../../domain/worktree-target.ts';
import type { RepoGitPort } from '../../ports/RepoGitPort';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

const NO_GIT = 'なし（git 管理外）';
const machine = { name: 'この Mac', kind: 'local' } as const;

/**
 * タスクがどこで動いているか（アプリのとき）。ワークツリーを持つタスクは場所を絶対パスにし、
 * 消えているワークツリー・ブランチには「（削除済み）」を付ける（状態は core の worktree.status = git から読む）。
 */
export class CoreTaskInfoAdapter implements TaskInfoPort {
  private readonly worktrees: CoreWorktreeAdapter;
  private readonly git: RepoGitPort;

  constructor(worktrees: CoreWorktreeAdapter, git: RepoGitPort) {
    this.worktrees = worktrees;
    this.git = git;
  }

  async info(task: Task): Promise<TaskInfo> {
    const repo = task.repo;
    const l = worktreeLaunch(task);
    if (task.kind === 'repo' || !l || !repo.root) {
      // プロジェクトそのもの・ワークツリーを作らずに動くタスク（git なしのプロジェクト・デモのタスク）は、リポジトリのフォルダ（本体 = main のワークツリー）で動く
      if (repo.git === false) return { branch: NO_GIT, worktree: NO_GIT, location: repo.root ?? '（不明）', machine };
      // 起動した直後は、プロジェクトのブランチをまだ読み終えていないことがあるので、無ければその場で読む
      const branch = repo.branch ?? (repo.root ? await this.git.branch(repo.root).catch(() => null) : null);
      return { branch: branch ?? '（不明）', worktree: 'main', location: repo.root ?? '（不明）', machine };
    }
    const [{ path }, status] = await Promise.all([this.worktrees.where(repo, l).catch(() => ({ path: l.location })), this.worktrees.status(task)]);
    const gone = (exists: boolean) => (exists ? '' : '（削除済み）');
    return { branch: `${l.branch}${gone(status.branchExists)}`, worktree: `${l.worktreeName}${gone(status.worktreeExists)}`, location: path, machine };
  }
}
