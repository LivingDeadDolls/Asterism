import type { AppContext } from '../../app/context';
import { objectArgs, type CommandArgs } from '../../domain/command';

const taskArg = { task: { type: 'string', description: 'タスクの ID。省略すると今開いているタスク' } };

/** 情報の区画の操作（ワークツリー・ローカルブランチの削除）。確認は ui.dialog で頼む。戻り値で外す。 */
export function registerTaskInfoCommands(app: AppContext): () => void {
  const { commands, tasks, ports, ui } = app;

  const cleanup = (target: 'worktree' | 'branch') => async (a: CommandArgs) => {
    const task = tasks.byId((a.task as string | undefined) ?? tasks.activeId ?? '');
    // プロジェクト本体・git なしのプロジェクトには、消すワークツリーもブランチもない
    if (!task || task.kind === 'repo' || task.repo.git === false) return;
    const [info, status] = await Promise.all([ports.taskInfo.info(task), ports.worktrees.status(task)]);
    if (target === 'worktree' ? status.worktreeExists : status.branchExists) ui.dialog = { kind: 'cleanup', task: task.id, target, info, status };
  };

  const offs = [
    commands.register({
      id: 'worktree.confirmRemove',
      title: 'ワークツリーを削除…',
      args: objectArgs(taskArg),
      when: 'activeTask && taskKind == task',
      run: cleanup('worktree'),
    }),
    commands.register({
      id: 'branch.confirmDelete',
      title: 'ローカルブランチを削除…',
      args: objectArgs(taskArg),
      when: 'activeTask && taskKind == task',
      run: cleanup('branch'),
    }),
  ];
  return () => offs.forEach((off) => off());
}
