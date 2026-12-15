import { objectArgs } from '../domain/command';
import type { AppContext } from './context';

const approvalArgs = objectArgs({
  session: { type: 'string', description: 'セッション（タスクの ID かサイドチャット）。省略すると今開いているタスク' },
  request: { type: 'string', description: '承認待ちの ID。省略すると一番古いもの' },
});

/**
 * 画面全体のコマンド（どの feature にも属さないもの）を登録する。戻り値で外す。
 * 画面の部品に属するコマンド（タブを開くなど）は、その部品が自分で登録する。
 */
export function registerAppCommands(app: AppContext): () => void {
  const { commands, ui, tasks, sessions, windows } = app;
  const offs = [
    commands.register({
      id: 'settings.open',
      title: '設定を開く',
      args: objectArgs({ category: { type: 'string', description: '最初に出すカテゴリ（例: keybindings）' } }),
      run: (a) => ui.openSettings((a.category as string | undefined) ?? null),
    }),
    commands.register({
      id: 'task.focus',
      title: 'タスクを開く',
      args: objectArgs({
        index: { type: 'integer', minimum: 1, description: '対応済みでないタスクの何番目か（⌘1〜⌘9）' },
        task: { type: 'string', description: 'タスクの ID（index より優先）' },
      }),
      when: '!taskWindow',
      hidden: true, // パレットからはタスクの切り替え（⌘P）で選ぶ
      run: (a) => {
        const id = (a.task as string | undefined) ?? tasks.openTasks[Number(a.index) - 1]?.id;
        if (id) return windows.select(id);
      },
    }),
    commands.register({
      id: 'approval.allow',
      title: '承認待ちを許可する',
      args: approvalArgs,
      when: 'approvalPending',
      run: (a) => resolve(a, true),
    }),
    commands.register({
      id: 'approval.deny',
      title: '承認待ちを拒否する',
      args: approvalArgs,
      when: 'approvalPending',
      run: (a) => resolve(a, false),
    }),
  ];

  function resolve(a: Record<string, unknown>, allow: boolean) {
    const session = (a.session as string | undefined) ?? tasks.activeId;
    if (!session) return;
    if (typeof a.request === 'string') sessions.resolve(session, a.request, allow);
    else sessions.resolveOldest(session, allow);
  }

  return () => offs.forEach((off) => off());
}
