import type { Setup } from '../domain/config/types.gen';
import type { RepoRef, Task, TaskLaunch } from '../domain/task';
import type { WorktreeCreated, WorktreeStatus } from '../domain/worktree-status';

/** タスクのワークツリーとローカルブランチ（作る・状態・片付け）。リモートのブランチには触らない。 */
export interface WorktreePort {
  /**
   * タスク作成で決めた場所（`launch.location`/`launch.worktreeName`）にワークツリーとブランチ（`launch.branch`）を作り、準備を流す。
   * `base` は分岐元の ref（設定 worktree.base_ref）
   */
  create(repo: RepoRef, launch: TaskLaunch, opts: { base: string; setup: Setup }): Promise<WorktreeCreated>;
  /** `launch` の場所と名前から作るワークツリーの絶対パス（`~/…` を解いたもの。create が作る場所と同じ） */
  pathOf(repo: RepoRef, launch: TaskLaunch): Promise<string>;
  /** 作ったワークツリーをタスクに結び付けて覚える（対応済みにしたときの片付けに使う。CLI の task.markDone でも片付く） */
  attach(task: Task, base?: string | null): Promise<void>;
  status(task: Task): Promise<WorktreeStatus>;
  /** ワークツリーを消す前の後片付け（設定 worktree.teardown.commands）を、ワークツリーの中で流す。失敗しても投げない（消すのは止めない） */
  teardown(task: Task, commands: string[]): Promise<void>;
  /**
   * ワークツリーのフォルダを消す（git worktree remove）。force はコミットしていない変更があっても消す。
   * dropSubmoduleCommits はサブモジュールにしか無いコミットがあっても（数えられなくても）消す（無ければ force でも断る）
   */
  removeWorktree(task: Task, force: boolean, dropSubmoduleCommits?: boolean): Promise<void>;
  /** ローカルブランチを消す（git branch -d / force なら -D）。blockIfUnpushed なら、このブランチにしかないコミットがあると force でも消さない */
  deleteBranch(task: Task, force: boolean, blockIfUnpushed: boolean): Promise<void>;
}
