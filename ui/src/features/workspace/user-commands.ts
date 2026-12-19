import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
import type { AppContext } from '../../app/context';
import { objectArgs } from '../../domain/command';
import type { UserCommand } from '../../domain/config/types.gen';
import { userCommandSpecs } from '../../domain/user-command';
import type { LayoutGate } from './layout-gate';
import { openAnotherPanel } from './layout-ops';

/**
 * 設定 terminal.commands のユーザーコマンドを `user.<名前>` として登録する。戻り値でまとめて外す。
 * 設定が変わったら外して登録し直す（Workspace の $effect）。実行すると新しいターミナルのタブでコマンド行を流す。
 */
export function registerUserCommands(app: AppContext, dock: DockviewApi, defs: Record<string, UserCommand> | undefined, gate: LayoutGate): () => void {
  const { commands, tasks, config, ui } = app;
  const offs = userCommandSpecs(defs).map(({ line, profile, ...info }) =>
    commands.register({
      ...info,
      args: objectArgs({ group: { type: 'string', description: 'タブを開くグループの ID。省略すると現在のグループ' } }),
      run: (a) => {
        const taskId = tasks.activeId;
        if (!taskId) return;
        // そのタスクの配置を出し終えてから開く（切り替えた直後は config.snapshot が前のタスクの設定のまま）
        return gate.run(
          taskId,
          () => {
            const group = typeof a.group === 'string' ? (dock.getGroup(a.group) as DockviewGroupPanel | undefined) : undefined;
            const terminal = config.snapshot?.config.terminal;
            openAnotherPanel(dock, 'terminal', taskId, {
              group,
              extra: { profile: profile ?? terminal?.default_profile, command: line },
              titleTemplate: terminal?.tab_title,
              beforeAdd: (id) => ui.freshTerminals.add(`${taskId}\n${id}`),
            });
          },
          () => commands.run(info.id, a),
        );
      },
    }),
  );
  return () => offs.forEach((off) => off());
}
