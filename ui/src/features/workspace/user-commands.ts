import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
import type { AppContext } from '../../app/context';
import { objectArgs } from '../../domain/command';
import type { UserCommand } from '../../domain/config/types.gen';
import { userCommandSpecs } from '../../domain/user-command';
import { openAnotherPanel } from './layout-ops';

/**
 * 設定 terminal.commands のユーザーコマンドを `user.<名前>` として登録する。戻り値でまとめて外す。
 * 設定が変わったら外して登録し直す（Workspace の $effect）。実行すると新しいターミナルのタブでコマンド行を流す。
 */
export function registerUserCommands(app: AppContext, dock: DockviewApi, defs: Record<string, UserCommand> | undefined): () => void {
  const { commands, tasks, config, ui } = app;
  const offs = userCommandSpecs(defs).map(({ line, profile, ...info }) =>
    commands.register({
      ...info,
      args: objectArgs({ group: { type: 'string', description: 'タブを開くグループの ID。省略すると現在のグループ' } }),
      run: (a) => {
        if (!tasks.activeId) return;
        const group = typeof a.group === 'string' ? (dock.getGroup(a.group) as DockviewGroupPanel | undefined) : undefined;
        const terminal = config.snapshot?.config.terminal;
        const taskId = tasks.activeId;
        openAnotherPanel(dock, 'terminal', taskId, {
          group,
          extra: { profile: profile ?? terminal?.default_profile, command: line },
          titleTemplate: terminal?.tab_title,
          beforeAdd: (id) => ui.freshTerminals.add(`${taskId}\n${id}`),
        });
      },
    }),
  );
  return () => offs.forEach((off) => off());
}
