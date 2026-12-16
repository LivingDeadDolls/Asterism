import type { Issue } from '../domain/issue';
import { READ_ONLY_RULES } from '../domain/research';
import { configContextOf, type RepoRef, type Task, type TaskLaunch } from '../domain/task';
import { baseOf } from '../domain/worktree-status';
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
  if (!noGit) {
    const target = (await ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name })).config.worktree;
    const made = await ports.worktrees.create(repo, launch, { base: target.base_ref, setup: target.setup });
    // shortcut: 準備の失敗はコンソールに出すだけ（ワークツリーは残る）。タスクの通知ができたらそこに出す
    if (made.setup.error) console.error(`ワークツリーの準備が失敗しました（${made.path}）: ${made.setup.error}`, made.setup.ran);
    base = baseOf(made.base);
  }
  const task = await tasks.add(repo, title, agent, launch, slug, issues, focus);
  // 片付けに使うので、作ったワークツリーをタスクに結び付ける（失敗してもタスクは使える。画面からの片付けは場所を自分で知っている）
  if (!noGit) await ports.worktrees.attach(task, base).catch((e) => console.error(`ワークツリーをタスク ${task.id} に結び付けられません`, e));
  // 調査のあいだはファイルの編集・削除・移動を止める（チャットとターミナルの Claude Code はこの承認ルールで止まる。ワークツリーを作ったら消す）
  if (launch.deferred) await ports.config.set('task', configContextOf(task), ['approval', 'rules'], READ_ONLY_RULES);
  return task;
}
