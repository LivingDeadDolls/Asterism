import type { Issue } from '../domain/issue';
import { READ_ONLY_RULES } from '../domain/research.ts';
import { configContextOf, type RepoRef, type Task, type TaskLaunch } from '../domain/task.ts';
import { baseOf } from '../domain/worktree-status.ts';
import { worktreeNameError } from '../domain/worktree-target.ts';
import type { AppContext } from './context';

/**
 * タスクを作る（タスク作成のダイアログと定期実行が使う）。git のプロジェクトなら、先にワークツリーとブランチを作る
 * （作れなければタスクも作らない）。分岐元と準備は、作る先のリポジトリの設定（.asterism.toml を含む）から読む。
 */
export async function createTask(
  app: Pick<AppContext, 'ports' | 'tasks'>,
  repo: RepoRef,
  title: string,
  agent: string,
  launch: TaskLaunch,
  slug: string,
  issues?: Issue[],
  /** 作ったタスクを開く（定期実行は false） */
  focus = true,
): Promise<Task> {
  const { ports, tasks } = app;
  // あとで作るタスクは、作るまでリポジトリ本体で動く
  const noGit = repo.git === false || !!launch.deferred;
  let base: string | null = null;
  let path = '';
  if (!noGit) {
    // ダイアログを通らない作成（定期実行）でも、場所の外や下の階層に作らない
    const badName = worktreeNameError(launch.worktreeName);
    if (badName) throw new Error(badName);
    // 定期実行は雛形を展開した値（{issue} は空）。空のまま作ると、場所そのものをワークツリーにして、エージェントはリポジトリ本体で動く
    if (!launch.branch.trim() || !launch.worktreeName.trim() || !launch.location.trim()) throw new Error('ブランチ名・ワークツリー名・ワークツリーの場所は空にできません');
    const target = (await ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name })).config.worktree;
    const made = await ports.worktrees.create(repo, launch, { base: target.base_ref, setup: target.setup });
    // shortcut: 準備の失敗はコンソールに出すだけ（ワークツリーは残る）。タスクの通知ができたらそこに出す
    if (made.setup.error) console.error(`ワークツリーの準備が失敗しました（${made.path}）: ${made.setup.error}`, made.setup.ran);
    base = baseOf(made.base);
    path = made.path;
  }
  let task: Task;
  try {
    task = await tasks.add(repo, title, agent, launch, slug, issues, focus);
  } catch (e) {
    if (noGit) throw e;
    // 持ち主のいないワークツリーを残さない（やり直すと同じ名前で作れない）。作ったばかりなので、消して失うものは無い
    const unowned = { repo, launch } as Task;
    try {
      await ports.worktrees.removeWorktree(unowned, true, true);
      await ports.worktrees.deleteBranch(unowned, true, true);
    } catch (cleanup) {
      const why = (x: unknown) => (x instanceof Error ? x.message : String(x));
      // 先頭の「タスクを作成できませんでした」は呼び出し元（ダイアログ・定期実行）が付ける
      throw new Error(`${why(e)}。作成したワークツリー ${path}（ブランチ ${launch.branch}）も削除できなかったため、git worktree remove と git branch -D で削除してからやり直してください（${why(cleanup)}）`);
    }
    throw e;
  }
  // 片付けに使うので、作ったワークツリーをタスクに結び付ける（失敗してもタスクは使える。画面からの片付けは場所を自分で知っている）
  if (!noGit) await ports.worktrees.attach(task, base).catch((e) => console.error(`ワークツリーをタスク ${task.id} に結び付けられません`, e));
  // 調査のあいだはファイルの編集・削除・移動を止める（チャットとターミナルの Claude Code はこの承認ルールで止まる。ワークツリーを作ったら消す）
  if (launch.deferred) {
    await ports.config.set('task', configContextOf(task), ['approval', 'rules'], READ_ONLY_RULES).catch((e) => {
      // タスクはできているので、作れなかったとは言わない（チャットは作成の途中のまま止まり、「始める」でルールを書き直す）
      throw new TaskNotStartedError(
        `タスクは作成しましたが、起動できませんでした。${launch.mode === 'chat' ? 'Chat タブの「開始」' : 'タブの ⌄ '}から開始してください。理由: 調査中のファイル編集を禁止するルールを保存できません（${e instanceof Error ? e.message : String(e)}）`,
      );
    });
  }
  return task;
}

/** タスクはできたが起動の準備で失敗した（作り直すと同じタスクが 2 つになる） */
export class TaskNotStartedError extends Error {}
