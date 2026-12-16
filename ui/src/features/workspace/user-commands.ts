import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
import type { AppContext } from '../../app/context';
import { agentLaunchLine } from '../../domain/agent-command-line';
import { objectArgs } from '../../domain/command';
import type { UserCommand } from '../../domain/config/types.gen';
import { userCommandSpecs } from '../../domain/user-command';
import { openAnotherPanel } from './layout-ops';

/**
 * 設定 terminal.commands のユーザーコマンドを `user.<名前>` として登録する。戻り値でまとめて外す。
 * 設定が変わったら外して登録し直す（Workspace の $effect）。実行すると新しいターミナルのタブでコマンド行を流す。
 * タブにはそのコマンドのロゴと名前を出し、環境変数を足す（`launcher`）。claude・codex にはフックと通知の引数を足す（状態の表示と通知のため）。
 */
export function registerUserCommands(app: AppContext, dock: DockviewApi, defs: Record<string, UserCommand> | undefined): () => void {
  const { commands, tasks, config, ui } = app;
  const offs = userCommandSpecs(defs).map(({ line, profile, name, ...info }) =>
    commands.register({
      ...info,
      args: objectArgs({ group: { type: 'string', description: 'タブを開くグループの ID。省略すると今のグループ' } }),
      run: (a) => {
        if (!tasks.activeId) return;
        const group = typeof a.group === 'string' ? (dock.getGroup(a.group) as DockviewGroupPanel | undefined) : undefined;
        const cfg = config.snapshot?.config;
        const taskId = tasks.activeId;
        openAnotherPanel(dock, 'terminal', taskId, {
          group,
          extra: { profile: profile ?? cfg?.terminal.default_profile, command: agentLaunchLine(line, cfg?.approval.mode ?? 'supervised'), launcher: name },
          titleTemplate: cfg?.terminal.tab_title,
          beforeAdd: (id) => ui.freshTerminals.add(`${taskId}\n${id}`),
        });
      },
    }),
  );
  return () => offs.forEach((off) => off());
}
