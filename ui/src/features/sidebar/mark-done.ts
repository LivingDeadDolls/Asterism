import type { AppContext } from '../../app/context';
import type { Cleanup } from '../../domain/core-event';

/** `order` で `current` の次の、開いてよいタスク。無ければ前のもの（近い順）。どちらも無ければ null */
export function nextOpenTask(order: string[], current: string, open: (id: string) => boolean): string | null {
  const i = order.indexOf(current);
  if (i === -1) return null;
  return order.slice(i + 1).find(open) ?? order.slice(0, i).reverse().find(open) ?? null;
}

/**
 * 画面の操作（カードのチェック・右クリックのメニュー・パレット）でタスクを対応済みにする。開いていたタスクなら、
 * サイドバーの順（プロジェクトの並び → その中のタスクの並び）で次の未対応のタスクへ移る。無ければ前のもの、それも無ければ何も開かない。
 * - 終わるのを待つ間に利用者がほかのタスクへ移っていたら、その操作を優先して移らない
 * - 別ウィンドウに出しているタスクには移らない。タスク専用のウィンドウでは移らない（そのタスクのための窓なので）
 * - CLI・ほかのウィンドウからの task.markDone はここを通らず、開いているタスクはそのまま（利用者が操作していない画面を切り替えない）
 * - サイドバーの検索の絞り込みと、プロジェクトの折りたたみは見ない（隠れていても未対応のタスクなら移る）
 */
export async function markDoneAndAdvance(
  { tasks, ui, windows }: Pick<AppContext, 'tasks' | 'ui' | 'windows'>,
  id: string,
  cleanup?: Cleanup,
): Promise<void> {
  const wasActive = tasks.activeId === id;
  await tasks.setDone(id, true, cleanup);
  if (!wasActive || ui.taskWindow || tasks.activeId !== id) return;
  const order = ui.sortRepos(tasks.repos.map((r) => [r.name, r] as [string, unknown])).flatMap(([name]) => tasks.tasksOf(name).map((t) => t.id));
  tasks.activeId = nextOpenTask(order, id, (t) => !!tasks.byId(t) && !tasks.isDone(t) && !windows.isDetached(t));
}
