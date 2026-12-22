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
   * タスクが動くワークツリー。保存済みの記録（worktree.get。CLI で付帯情報なしに worktree.attach したタスクも）→ 付帯情報（launch）の順に決め、
   * どちらも無ければ null（リポジトリ本体で動く）。差分・ソース管理・ファイル一覧（tree）・ターミナル（CoreTerminalAdapter.cwd）・情報の欄が同じ場所を使う。
   * 記録の持ち主は core が確かめる（同じ場所をほかのタスクも記録していたら worktree.get が断る）。ここでは握りつぶさない。
   * 状態・後片付け・削除も同じ場所を使う（情報の欄・確認画面に出した場所と、消す場所を食い違わせない）
   */
  async locate(task: Task): Promise<{ repoRoot: string; path: string; branch: string; base: string | null; recorded: boolean; exists?: boolean } | null> {
    // 調査中のタスクは、ワークツリーに移るまでリポジトリ本体で動く（移す途中で失敗して記録だけ残っても、本体のまま。片付けもしない。
    // 記録が残っていれば、対応済みにしたときに core が記録で片付ける）
    if (task.kind === 'repo' || task.repo.git === false || task.launch?.deferred) return null;
    // ID の無いタスク（作ったワークツリーを、タスクの登録に失敗して巻き戻すとき）は記録を持たない
    const record = task.id
      ? ((await this.core.run('worktree.get', { task: task.id })) as { repoRoot: string; path: string; branch: string; base?: string; exists?: boolean } | null)
      : null;
    if (record) return { repoRoot: record.repoRoot, path: record.path, branch: record.branch, base: record.base ?? null, recorded: true, exists: record.exists !== false };
    const l = worktreeLaunch(task);
    return l ? { ...(await this.where(task.repo, l)), base: null, recorded: false } : null;
  }

  /**
   * locate の場所と、その状態（記録の無い場所を別のタスクが持っていれば、worktree.status は無いものと答える）。
   * 状態を読めないときは status と同じく「無い」にする。場所を決められない（worktree.get が断った）ときはエラー
   */
  async place(task: Task): Promise<{ path: string; branch: string; status: WorktreeStatus } | null> {
    const at = await this.locate(task);
    if (!at) return null;
    const { repoRoot, path, branch } = at;
    const status = await (this.core.run('worktree.status', { repoRoot, path, branch, task: task.id }) as Promise<WorktreeStatus>).catch((e) => {
      console.error(`タスク ${task.id} のワークツリーの状態を読めません`, e);
      return NO_WORKTREE;
    });
    return { path, branch, status };
  }

  /**
   * 差分・ソース管理・ファイル一覧に使う、タスクのフォルダと分岐元（locate）。ワークツリーの無いタスク（プロジェクトそのもの・あとで作るタスク・
   * CLI で付帯情報なしに足したタスク）はリポジトリ本体（分岐元なし = HEAD と比べる。K67）。分岐元は記録から読む（記録が無い・古い記録なら null）。
   * 見本の表示はブラウザの偽の core だけ（composition.ts）。ここでは偽物に逃がさず、git でない・フォルダの分からないプロジェクトは断る
   */
  async tree(task: Task): Promise<{ path: string; base: string | null }> {
    if (task.repo.git === false) throw new Error(`プロジェクト ${task.repo.name} は git で管理されていません`);
    const at = await this.locate(task);
    if (!at) {
      if (!task.repo.root) throw new Error(`プロジェクト ${task.repo.name} のフォルダが見つかりません`);
      return { path: task.repo.root, base: null };
    }
    if (at.recorded) {
      // 消えた・別のリポジトリが同じ場所に置き直した（core の worktree.get が確かめる）: 別のプロジェクトのファイルを読み書きしない
      if (!at.exists) throw new Error('このタスクのワークツリーがありません（削除されたか、別のリポジトリが同じ場所を使っています）');
      return { path: at.path, base: at.base };
    }
    // 記録が無い（結び付ける前の古いタスク・同じ場所を別のタスクが使い直して外れた）: 別のタスクが持っている場所は使わない
    const status = (await this.core.run('worktree.status', { repoRoot: at.repoRoot, path: at.path, branch: at.branch, task: task.id })) as WorktreeStatus & { taken?: boolean };
    if (status.taken) throw new Error(`タスク ${task.title} のワークツリーの場所（${at.path}）は、別のタスクが使用しています`);
    // 消えた・別のリポジトリが同じ場所に置いた: 記録があるときと同じく読み書きしない
    if (!status.worktreeExists) throw new Error('このタスクのワークツリーがありません（削除されたか、別のリポジトリが同じ場所を使っています）');
    return { path: at.path, base: null };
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
    try {
      const at = await this.locate(task);
      if (!at) return NO_WORKTREE;
      return (await this.core.run('worktree.status', { repoRoot: at.repoRoot, path: at.path, branch: at.branch, task: task.id })) as WorktreeStatus;
    } catch (e) {
      console.error(`タスク ${task.id} のワークツリーの状態を読めません`, e);
      return NO_WORKTREE;
    }
  }

  async teardown(task: Task, commands: string[]): Promise<void> {
    if (!commands.length) return;
    try {
      const at = await this.locate(task);
      if (!at) return;
      const { repoRoot, path, branch } = at;
      // ブランチとタスクも渡す（同じ場所を別のタスクが使い直していたら、そちらで流さない）
      const report = (await this.core.run('worktree.teardown', { repoRoot, path, branch, task: task.id, commands })) as { error?: string | null };
      if (report.error) console.warn(`タスク ${task.id} の後片付け（worktree.teardown）が途中で止まりました`, report.error);
    } catch (e) {
      console.warn(`タスク ${task.id} の後片付け（worktree.teardown）を流せません`, e);
    }
  }

  async removeWorktree(task: Task, force: boolean, dropSubmoduleCommits = false): Promise<void> {
    const at = await this.locate(task);
    if (!at) return;
    const { repoRoot, path, branch } = at;
    // ブランチとタスクも渡す（同じ場所を別のタスクが使い直していたら、そちらを消さない）
    await this.core.run('worktree.remove', { repoRoot, path, branch, task: task.id, force, dropSubmoduleCommits });
  }

  async deleteBranch(task: Task, force: boolean, blockIfUnpushed: boolean): Promise<void> {
    const at = await this.locate(task);
    if (!at) return;
    await this.core.run('worktree.deleteBranch', { repoRoot: at.repoRoot, branch: at.branch, task: task.id, force, blockIfUnpushed });
  }
}
