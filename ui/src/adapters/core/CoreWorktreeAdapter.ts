import type { Setup } from '../../domain/config/types.gen';
import type { RepoRef, Task, TaskLaunch } from '../../domain/task';
import type { WorktreeCreated, WorktreeStatus } from '../../domain/worktree-status';
import { worktreeLaunch, worktreePath } from '../../domain/worktree-target.ts';
import type { CorePort } from '../../ports/CorePort';
import type { WorktreePort } from '../../ports/WorktreePort';

export const NO_WORKTREE: WorktreeStatus = { uncommitted: 0, unpushed: 0, submoduleUnpushed: 0, submoduleUnknown: 0, worktreeExists: false, branchExists: false };

/** 設定に書いたパス（`~/.asterism/...` など）を絶対パスにする関数。アプリでは src-tauri の path_resolve。 */
export type ResolvePath = (path: string) => Promise<string>;

/**
 * 本物のワークツリー（core の worktree.* → asterism-adapter-git）。アプリ（Tauri）で使う。
 * 場所は `~/.asterism/...` などのまま設定とタスクの付帯情報に書くので、呼ぶ前に絶対パスにする。
 */
export class CoreWorktreeAdapter implements WorktreePort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly resolve: ResolvePath;

  constructor(core: CorePort, resolve: ResolvePath) {
    this.core = core;
    this.resolve = resolve;
  }

  /** core に渡すリポジトリ・フォルダ・ブランチ。 */
  async where(repo: RepoRef, launch: TaskLaunch): Promise<{ repoRoot: string; path: string; branch: string }> {
    if (!repo.root) throw new Error(`プロジェクト ${repo.name} のフォルダが見つかりません`);
    return { repoRoot: repo.root, path: worktreePath(await this.resolve(launch.location), launch.worktreeName), branch: launch.branch };
  }

  async pathOf(repo: RepoRef, launch: TaskLaunch): Promise<string> {
    return (await this.where(repo, launch)).path;
  }

  async create(repo: RepoRef, launch: TaskLaunch, opts: { base: string; setup: Setup }): Promise<WorktreeCreated> {
    const where = await this.where(repo, launch);
    const out = (await this.core.run('worktree.create', { ...where, base: opts.base, setup: opts.setup })) as Omit<WorktreeCreated, 'path'>;
    return { ...out, path: where.path };
  }

  /**
   * 差分・ソース管理・ファイル一覧に使う、タスクのフォルダと分岐元。ワークツリーを持つタスクはそのワークツリー。
   * それ以外（プロジェクトそのもの・あとで作るタスク・CLI で付帯情報なしに足したタスク）はリポジトリ本体（分岐元なし = HEAD と比べる。K67）で、
   * ターミナルの作業フォルダ（CoreTerminalAdapter.cwd）と同じ場所。分岐元は結び付けたときの記録から読む（記録が無い・古い記録なら null）。
   * 見本の表示はブラウザの偽の core だけ（composition.ts）。ここでは偽物に逃がさず、git でない・フォルダの分からないプロジェクトは断る
   */
  async tree(task: Task): Promise<{ path: string; base: string | null }> {
    const l = worktreeLaunch(task);
    if (!l) {
      if (task.repo.git === false) throw new Error(`プロジェクト ${task.repo.name} は git で管理されていません`);
      if (!task.repo.root) throw new Error(`プロジェクト ${task.repo.name} のフォルダが見つかりません`);
      return { path: task.repo.root, base: null };
    }
    const record = (await this.core.run('worktree.get', { task: task.id })) as { path: string; base?: string } | null;
    if (record) return { path: record.path, base: record.base ?? null };
    // 記録が無い（結び付ける前の古いタスク・同じ場所を別のタスクが使い直して外れた）: 別のタスクが持っている場所は使わない
    const where = await this.where(task.repo, l);
    const status = (await this.core.run('worktree.status', { ...where, task: task.id })) as WorktreeStatus & { taken?: boolean };
    if (status.taken) throw new Error(`タスク ${task.title} のワークツリーの場所（${where.path}）は、別のタスクが使用しています`);
    return { path: where.path, base: null };
  }

  async attach(task: Task, base: string | null = null): Promise<void> {
    const l = worktreeLaunch(task);
    if (l) await this.core.run('worktree.attach', { task: task.id, ...(await this.where(task.repo, l)), ...(base ? { base } : {}) });
  }

  /**
   * 失われるかもしれない変更。ワークツリーを持たないタスク・調べられないとき（フォルダが消えた、場所が相対パス）は「無い」。
   * 失敗させない: 呼ぶ側（対応済みにする）が止まって、タスクを対応済みにできなくなるため。
   */
  async status(task: Task): Promise<WorktreeStatus> {
    const l = worktreeLaunch(task);
    if (!l) return NO_WORKTREE;
    try {
      return (await this.core.run('worktree.status', { ...(await this.where(task.repo, l)), task: task.id })) as WorktreeStatus;
    } catch (e) {
      console.error(`タスク ${task.id} のワークツリーの状態を読めません`, e);
      return NO_WORKTREE;
    }
  }

  async teardown(task: Task, commands: string[]): Promise<void> {
    const l = worktreeLaunch(task);
    if (!l || !commands.length) return;
    const { repoRoot, path, branch } = await this.where(task.repo, l);
    try {
      // ブランチとタスクも渡す（同じ場所を別のタスクが使い直していたら、そちらで流さない）
      const report = (await this.core.run('worktree.teardown', { repoRoot, path, branch, task: task.id, commands })) as { error?: string | null };
      if (report.error) console.warn(`タスク ${task.id} の後片付け（worktree.teardown）が途中で止まりました`, report.error);
    } catch (e) {
      console.warn(`タスク ${task.id} の後片付け（worktree.teardown）を流せません`, e);
    }
  }

  async removeWorktree(task: Task, force: boolean, dropSubmoduleCommits = false): Promise<void> {
    const l = worktreeLaunch(task);
    if (!l) return;
    const { repoRoot, path, branch } = await this.where(task.repo, l);
    // ブランチとタスクも渡す（同じ場所を別のタスクが使い直していたら、そちらを消さない）
    await this.core.run('worktree.remove', { repoRoot, path, branch, task: task.id, force, dropSubmoduleCommits });
  }

  async deleteBranch(task: Task, force: boolean, blockIfUnpushed: boolean): Promise<void> {
    const l = worktreeLaunch(task);
    if (!l) return;
    const { repoRoot, branch } = await this.where(task.repo, l);
    await this.core.run('worktree.deleteBranch', { repoRoot, branch, task: task.id, force, blockIfUnpushed });
  }
}
