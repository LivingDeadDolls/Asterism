import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
import type { CommandRegistry } from '../../app/commands';
import { objectArgs, type ArgSchema, type CommandArgs } from '../../domain/command';
import type { ResolvedConfig } from '../../domain/config/snapshot';
import type { LayoutPreset, PanelKind } from '../../domain/config/types.gen';
import type { Resolved } from '../../domain/config/resolved';
import { applyPreset, openAnotherPanel, openPanel } from './layout-ops';

const groupArg: Record<string, ArgSchema> = { group: { type: 'string', description: 'タブを開くグループの ID。省略すると今のグループ' } };

/** タブの並び（作業画面）のコマンドを登録する。戻り値でまとめて外す。 */
export function registerWorkspaceCommands(
  commands: CommandRegistry,
  dock: DockviewApi,
  activeTask: () => string | null,
  config: () => ResolvedConfig | undefined,
): () => void {
  const group = (a: CommandArgs) => (typeof a.group === 'string' ? (dock.getGroup(a.group) as DockviewGroupPanel | undefined) : undefined);
  const open = (kind: PanelKind) => (a: CommandArgs) => {
    const task = activeTask();
    if (task) openPanel(dock, kind, task, group(a));
  };
  const preset = (p: Resolved<LayoutPreset> | undefined) => {
    const task = activeTask();
    if (p && task) applyPreset(dock, p, task);
  };
  const offs = [
    commands.register({ id: 'panel.openChat', title: 'Chat タブを開く', args: objectArgs(groupArg), when: 'activeTask', run: open('chat') }),
    commands.register({ id: 'panel.openDiff', title: 'Diff タブを開く', args: objectArgs(groupArg), when: 'activeTask', run: open('diff') }),
    commands.register({ id: 'panel.openTerminal', title: 'Terminal タブを開く', args: objectArgs(groupArg), when: 'activeTask', run: open('terminal') }),
    commands.register({
      id: 'terminal.new',
      title: '新しいターミナル',
      args: objectArgs({
        ...groupArg,
        profile: { type: 'string', description: 'terminal.profiles の名前。省略すると terminal.default_profile' },
        direction: { type: 'string', enum: ['within', 'right', 'below'], description: 'within（タブとして）・right・below（分割）' },
      }),
      when: 'activeTask',
      run: (a) => {
        const task = activeTask();
        if (!task) return;
        const direction = (a.direction as 'within' | 'right' | 'below' | undefined) ?? 'within';
        openAnotherPanel(dock, 'terminal', task, { group: group(a), direction, extra: { profile: (a.profile as string | undefined) ?? config()?.terminal.default_profile } });
      },
    }),
    commands.register({ id: 'layout.reset', title: 'レイアウトを初期配置に戻す', when: 'activeTask', run: () => preset(config()?.layout.default) }),
    commands.register({
      id: 'layout.apply',
      title: 'layout.presets の配置にする',
      args: objectArgs({ name: { type: 'string', description: 'layout.presets の名前' } }, ['name']),
      when: 'activeTask',
      run: (a) => preset(config()?.layout.presets[a.name as string]),
    }),
  ];
  return () => offs.forEach((off) => off());
}
