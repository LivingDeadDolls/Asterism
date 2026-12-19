import { tick } from 'svelte';
import type { AppContext } from './context';

/** そのタスクを開き、エージェントが動いているタブ（パネル）を選ぶ（エージェントの一覧・メニューバーのアイコンから） */
export async function focusAgentTab(app: AppContext, task: string, panel?: string) {
  if (!app.tasks.byId(task)) return;
  await app.windows.select(task);
  await tick(); // タスクの配置を出してから、そのタブを選ぶ
  // 別ウィンドウのタスクは、そのウィンドウを前に出すだけ（パネルの ID はタスクをまたいで同じなので、ここで選ぶと別のタスクのタブが変わる）
  if (panel && app.tasks.activeId === task) app.commands.run('tab.focus', { panel });
}
