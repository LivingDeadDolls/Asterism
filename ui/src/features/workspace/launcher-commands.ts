import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
import type { AppContext } from '../../app/context';
import { agentLaunchLine, canStartReadOnly } from '../../domain/agent-command-line';
import { profileKeyOfCommand } from '../../domain/terminal-provider';
import { objectArgs, type CommandArgs } from '../../domain/command';
import { configContextOf } from '../../domain/task';
import type { Launcher } from '../../domain/config/types.gen';
import type { LayoutGate } from './layout-gate';
import { openAnotherPanel, openPanel } from './layout-ops';

/**
 * 起動項目（設定 layout.menus.launchers）を `launch.<id>` として登録する。戻り値でまとめて外す。
 * 設定が変わったら外して登録し直す（Workspace の $effect）。キー割り当てとパレットからも呼べる。
 * - command: 新しいターミナルのタブでコマンドを流す。タブにはこの項目のロゴと名前を出し、環境変数を足す（`launcher`）。
 *   claude・codex にはフックと通知の引数を足す（状態の表示と通知のため）
 * - terminal: 新しいターミナル。diff: Diff タブ
 */
export function registerLauncherCommands(app: AppContext, dock: DockviewApi, launchers: Launcher[], gate: LayoutGate): () => void {
  const { commands, tasks, config, ui } = app;
  const offs = launchers
    .filter((l) => l.kind !== 'command' || l.command?.trim())
    .map((l) =>
      commands.register({
        id: `launch.${l.id}`,
        title: `起動: ${l.label}`,
        when: 'activeTask',
        args: objectArgs({ group: { type: 'string', description: 'タブを開くグループの ID。省略すると現在のグループ' } }),
        run: (a) => {
          const taskId = tasks.activeId;
          // そのタスクの配置を出し終えてから開く（切り替えた直後は config.snapshot が前のタスクの設定のまま）
          if (taskId) return gate.run(taskId, () => launch(l, a, taskId), () => commands.run(`launch.${l.id}`, a));
        },
      }),
    );

  async function launch(l: Launcher, a: CommandArgs, taskId: string) {
    const group = typeof a.group === 'string' ? (dock.getGroup(a.group) as DockviewGroupPanel | undefined) : undefined;
    const cfg = config.snapshot?.config;
    if (l.kind === 'diff') return openPanel(dock, 'diff', taskId, group);
    const deferred = !!tasks.byId(taskId)?.launch?.deferred;
    // 調査中（リポジトリ本体）は、読み取りだけで起動できないエージェントを起動しない
    if (deferred && l.kind === 'command' && !canStartReadOnly(l.command!)) {
      ui.notice = `調査中のタスクでは、ファイルの書き換えを禁止できないため ${l.label} を起動できません`;
      return;
    }
    let command: string | undefined;
    if (l.kind === 'command') {
      try {
        // 起動するエージェント（タスクのエージェントと違うことがある）の上書きで読む
        const { mode, mcp } = await config.terminalLaunchOf({ ...configContextOf(tasks.byId(taskId)), agent: profileKeyOfCommand(l.command!, cfg?.agents.profiles) });
        command = agentLaunchLine(l.command!, mode, deferred, mcp);
      } catch (e) {
        ui.notice = `設定を読み込めないため ${l.label} を起動しません: ${e instanceof Error ? e.message : String(e)}`;
        return;
      }
    }
    openAnotherPanel(dock, 'terminal', taskId, {
      group,
      extra: { profile: cfg?.terminal.default_profile, ...(command ? { command, launcher: l.id } : {}) },
      // 起動項目のタブは、見出しに出す起動項目の名前をタブ名にする（メモの送り先などで見出しと同じ名前で見分けるため）
      ...(command ? { title: l.label } : {}),
      titleTemplate: cfg?.terminal.tab_title,
      beforeAdd: (id) => ui.freshTerminals.add(`${taskId}\n${id}`),
    });
  }

  return () => offs.forEach((off) => off());
}
