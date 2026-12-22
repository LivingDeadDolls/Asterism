import { configContextOf } from '../domain/task';
import type { AppContext } from './context';

/**
 * 開いているタスクの設定（config.snapshot）をまだ読み終えていなければ、そのタスクの ID。読み終えていれば（タスクを開いていなければ）null。
 * タスクを切り替えた直後は、表示中の設定が前のタスクのまま（配置を出す条件 layout-switch.ts と同じ見方）
 */
export function configPendingTask({ tasks, config }: Pick<AppContext, 'tasks' | 'config'>): string | null {
  const id = tasks.activeId;
  return id && !(tasks.active && config.isLoadedFor(configContextOf(tasks.active))) ? id : null;
}
