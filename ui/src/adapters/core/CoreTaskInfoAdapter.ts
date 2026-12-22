import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import type { RepoGitPort } from '../../ports/RepoGitPort';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';
import { worktreeLaunch, worktreePath } from '../../domain/worktree-target.ts';
import { NO_WORKTREE, type CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

const NO_GIT = 'なし（Git 管理外）';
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
    // ターミナル・差分と同じ場所（記録 → 付帯情報）。worktree.get が断ったら、別の場所を見せずにエラーにする
    const at = repo.root
      ? await this.worktrees.place(task).catch(async (e) => {
          // 付帯情報の場所を絶対パスにできない（相対パス）ときだけ、書いたままの場所を見せる。worktree.get の断りは握りつぶさない
          const l = worktreeLaunch(task);
          if (!l || (await this.worktrees.where(repo, l).then(() => true, () => false))) throw e;
          return { path: worktreePath(l.location, l.worktreeName), branch: l.branch, status: NO_WORKTREE };
        })
      : null;
    if (!at) {
      // プロジェクトそのもの・ワークツリーを作らずに動くタスク（git なしのプロジェクト・デモのタスク）は、リポジトリのフォルダ（本体 = main のワークツリー）で動く
      if (repo.git === false) return { branch: NO_GIT, worktree: NO_GIT, location: repo.root ?? '（不明）', machine };
      // 起動した直後は、プロジェクトのブランチをまだ読み終えていないことがあるので、無ければその場で読む
      const branch = repo.branch ?? (repo.root ? await this.git.branch(repo.root).catch(() => null) : null);
      return { branch: branch ?? '（不明）', worktree: 'main', location: repo.root ?? '（不明）', machine };
    }
    const { path, branch, status } = at;
    const gone = (exists: boolean) => (exists ? '' : '（削除済み）');
    const name = path.split('/').filter(Boolean).at(-1) ?? path;
    return { branch: `${branch}${gone(status.branchExists)}`, worktree: `${name}${gone(status.worktreeExists)}`, location: path, machine };
  }
}
