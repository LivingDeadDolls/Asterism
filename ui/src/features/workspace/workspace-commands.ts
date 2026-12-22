import type { DockviewApi, DockviewGroupPanel } from 'dockview-core';
import type { AppContext } from '../../app/context';
import { configPendingTask } from '../../app/config-pending';
import { objectArgs, type ArgSchema, type CommandArgs } from '../../domain/command';
import { profileKeyOfCommand } from '../../domain/terminal-provider';
import type { LayoutPreset, PanelKind } from '../../domain/config/types.gen';
import type { Resolved } from '../../domain/config/resolved';
import { inBulk } from './bulk';
import type { LayoutGate } from './layout-gate';
import { applyPreset, openAnotherPanel, openPanel } from './layout-ops';
import { busyReason } from './tab-busy';
import { resumeLine } from '../../domain/agent-command-line';
import { configContextOf, type Task } from '../../domain/task';

const groupArg: Record<string, ArgSchema> = { group: { type: 'string', description: 'タブを開くグループの ID。省略すると現在のグループ' } };
const panelArg: Record<string, ArgSchema> = { panel: { type: 'string', description: 'タブ（パネル）の ID。省略すると現在のタブ' } };

/** タブの並び（作業画面）のコマンドと、file.open の開く先（Diff タブ）を登録する。戻り値でまとめて外す。 */
export function registerWorkspaceCommands(app: AppContext, dock: DockviewApi, gate: LayoutGate): () => void {
  const { commands, tasks, config, ui, files } = app;
  const group = (a: CommandArgs) => (typeof a.group === 'string' ? (dock.getGroup(a.group) as DockviewGroupPanel | undefined) : undefined);
  const panel = (a: CommandArgs) => (typeof a.panel === 'string' ? dock.getPanel(a.panel) : dock.activePanel);
  // タブを足す操作は、そのタスクの配置を出し終えてから（設定 config.snapshot もそのタスクのものになってから）流す
  const open = (kind: PanelKind) => (a: CommandArgs) => {
    const id = tasks.activeId;
    if (id) return gate.run(id, () => openPanel(dock, kind, id, group(a)));
  };
  // 配置を作り直す: 外れるターミナルは止めない（タブを閉じたのではないので）
  const preset = (pick: () => Resolved<LayoutPreset> | undefined) => {
    const id = tasks.activeId;
    if (!id) return;
    gate.run(id, () => {
      const p = pick();
      if (p) inBulk(() => applyPreset(dock, p, id));
    });
  };
  let seq = 0;
  const offs = [
    commands.register({ id: 'panel.openChat', title: 'Chat タブを開く', args: objectArgs(groupArg), when: 'activeTask', run: open('chat') }),
    commands.register({ id: 'panel.openDiff', title: 'Diff タブを開く', args: objectArgs(groupArg), when: 'activeTask', run: open('diff') }),
    commands.register({ id: 'panel.openTerminal', title: 'Terminal タブを開く', args: objectArgs(groupArg), when: 'activeTask', run: open('terminal') }),
    commands.register({ id: 'panel.openPreview', title: 'Preview タブを開く', args: objectArgs(groupArg), when: 'activeTask', run: open('preview') }),
    commands.register({
      id: 'terminal.new',
      title: '新しいターミナル',
      argChoices: {
        profile: () => {
          const t = config.snapshot?.config.terminal;
          return Object.keys(t?.profiles ?? {}).map((p) => ({ value: p, title: p, detail: p === t?.default_profile ? '既定' : undefined }));
        },
      },
      args: objectArgs({
        ...groupArg,
        profile: { type: 'string', description: 'terminal.profiles の名前。省略すると terminal.default_profile' },
        direction: {
          type: 'string',
          oneOf: [
            { const: 'right', title: '右に分割' },
            { const: 'below', title: '下に分割' },
          ],
          description: '分割する向き。省略するとタブとして追加',
        },
        command: { type: 'string', description: '開いたターミナルで実行するコマンド（例: gh auth login）' },
      }),
      when: 'activeTask',
      run: (a) => {
        const taskId = tasks.activeId;
        if (!taskId) return;
        // 設定を読み終える前に渡されたプロファイル・コマンドは、前のタスクの設定（メニュー・パレットの選択肢）から選んだものかもしれず、決め直せないので開かない（キーは keyboard.ts が読み終えてから引き直す）
        if ((a.profile !== undefined || a.command !== undefined) && configPendingTask(app)) {
          ui.notice = 'タスクの設定を読み込み中のため、ターミナルを開きませんでした。もう一度実行してください';
          return;
        }
        return gate.run(taskId, () => newTerminal(a, taskId));
      },
    }),
    commands.register({
      id: 'tab.close',
      title: 'タブを閉じる',
      args: objectArgs({ ...panelArg, force: { type: 'boolean', description: '実行中でも確認せずに閉じる' } }),
      when: 'activeTask',
      run: (a) => {
        const p = panel(a);
        if (!p) return;
        const reason = a.force ? null : busyReason(app, p);
        if (reason) ui.dialog = { kind: 'closeTab', title: p.title ?? p.id, reason, confirm: () => p.api.close() };
        else p.api.close();
      },
    }),
    commands.register({
      id: 'agentSession.resume',
      title: 'セッションを再開…',
      args: objectArgs(
        {
          ...groupArg,
          agent: { type: 'string', description: 'コマンド名（claude・codex）' },
          id: { type: 'string', description: 'セッション ID' },
          fork: { type: 'boolean', description: '同じ会話から分岐した別のセッションとして開始する' },
        },
        ['agent', 'id'],
      ),
      when: 'activeTask',
      run: (a) => {
        const task = tasks.active;
        if (task) return gate.run(task.id, () => resume(a, task));
      },
    }),
    commands.register({
      id: 'launchers.customize',
      title: '起動項目のカスタマイズ…',
      run: () => (ui.dialog = { kind: 'launchers' }),
    }),
    commands.register({
      id: 'tab.closeOthers',
      title: 'その他のタブを閉じる',
      args: objectArgs({ ...panelArg, force: { type: 'boolean', description: '実行中のタブがあっても確認せずに閉じる' } }),
      when: 'activeTask',
      run: (a) => {
        const p = panel(a);
        if (!p) return;
        // 同じタブ列の、ほかのタブ（VS Code の「その他を閉じる」と同じ範囲）
        const others = p.group.panels.filter((o) => o.id !== p.id);
        const reason = a.force ? null : (others.map((o) => busyReason(app, o)).find((r) => r) ?? null);
        const closeAll = () => others.forEach((o) => o.api.close());
        if (reason) ui.dialog = { kind: 'closeTab', title: `その他のタブ ${others.length} 個`, reason, confirm: closeAll };
        else closeAll();
      },
    }),
    commands.register({
      id: 'tab.focus',
      title: 'タブに切り替える',
      argChoices: { panel: () => dock.panels.map((p) => ({ value: p.id, title: p.title ?? p.id })) },
      args: objectArgs({ panel: { type: 'string', description: 'タブ（パネル）の ID' } }, ['panel']),
      run: (a) => panel(a)?.api.setActive(),
    }),
    commands.register({ id: 'layout.reset', title: 'レイアウトをリセット', when: 'activeTask', run: () => preset(() => config.snapshot?.config.layout.default) }),
    commands.register({
      id: 'layout.apply',
      title: 'レイアウトを適用',
      argChoices: { name: () => Object.keys(config.snapshot?.config.layout.presets ?? {}).map((n) => ({ value: n, title: n })) },
      args: objectArgs({ name: { type: 'string', description: 'layout.presets の名前' } }, ['name']),
      when: 'activeTask',
      run: (a) => preset(() => config.snapshot?.config.layout.presets[a.name as string]),
    }),
    // 既定の開く先: Diff タブを開いて、そのファイルの差分の位置へ動かす（エディタは入れない。DESIGN §2）
    files.register('diff', (t) => {
      if (!tasks.activeId) return;
      openPanel(dock, 'diff', tasks.activeId);
      ui.revealFile = { task: tasks.activeId, path: t.path, line: t.line, seq: ++seq };
    }),
  ];

  function newTerminal(a: CommandArgs, taskId: string) {
    const direction = (a.direction as 'within' | 'right' | 'below' | undefined) ?? 'within';
    const profile = (a.profile as string | undefined) ?? config.snapshot?.config.terminal.default_profile;
    const command = typeof a.command === 'string' && a.command.trim() ? a.command : undefined;
    openAnotherPanel(dock, 'terminal', taskId, {
      group: group(a),
      direction,
      extra: { profile, ...(command ? { command } : {}) },
      titleTemplate: config.snapshot?.config.terminal.tab_title,
      // 新しく開いたときだけコマンドを流す（起動項目と同じ）
      beforeAdd: command ? (id) => ui.freshTerminals.add(`${taskId}\n${id}`) : undefined,
    });
  }

  async function resume(a: CommandArgs, task: Task) {
    let launch;
    try {
      // 再開するエージェント（タスクのエージェントと違うことがある）の上書きで読む
      launch = await config.terminalLaunchOf({ ...configContextOf(task), agent: profileKeyOfCommand(String(a.agent), config.snapshot?.config.agents.profiles) });
    } catch (e) {
      ui.notice = `設定を読み込めないため再開しません: ${e instanceof Error ? e.message : String(e)}`;
      return;
    }
    const line = resumeLine(String(a.agent), String(a.id), a.fork === true, launch.mode, !!task.launch?.deferred, launch.mcp);
    if (!line) return;
    const terminal = config.snapshot?.config.terminal;
    openAnotherPanel(dock, 'terminal', task.id, {
      group: group(a),
      extra: { profile: terminal?.default_profile, command: line },
      titleTemplate: terminal?.tab_title,
      beforeAdd: (id) => ui.freshTerminals.add(`${task.id}\n${id}`),
    });
  }

  return () => offs.forEach((off) => off());
}
