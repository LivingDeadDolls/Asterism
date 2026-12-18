import type { AppContext } from '../../app/context';
import { objectArgs, type CommandArgs } from '../../domain/command';
import { editorCommand } from '../../domain/editor-command';
import { absolutePath } from '../../domain/explorer-path';

const pathArg = { path: { type: 'string', description: '作業ツリーからの相対パス' } };
const dirArg = { dir: { type: 'string', description: '作るフォルダ（作業ツリーからの相対パス。空なら一番上）' } };
// 本物の作業ツリーがあるときだけ（見本のタスクとブラウザ版では、右クリックのメニューで押せなくする）
const when = 'explorerWritable';

/**
 * エクスプローラーの行の操作（右クリックのメニュー。設定 layout.menus.explorer_context）をコマンドにして登録する。戻り値で外す。
 * どれも今開いているタスクの作業ツリーに対して動く。名前の入力と削除の確認は ui.dialog で頼む。
 */
export function registerExplorerCommands(app: AppContext): () => void {
  const { commands, tasks, ports, ui, config } = app;

  /** 今のタスクと、その作業ツリーの一番上 */
  async function worktree() {
    const task = tasks.active;
    const root = task ? await ports.files.root(task) : null;
    if (!task || !root) throw new Error('見本のタスクのファイルは扱えません');
    return { task, root };
  }
  const rel = (a: CommandArgs) => String(a.path ?? a.dir ?? '');
  // メニューから呼ぶと失敗は console にしか出ないので、画面の下に一言出す
  const tell = (run: (a: CommandArgs) => Promise<unknown>) => (a: CommandArgs) =>
    run(a).catch((e: unknown) => (ui.notice = e instanceof Error ? e.message : String(e)));

  const offs = [
    commands.register({
      id: 'explorer.openInEditor',
      title: '外部のエディタで開く',
      args: objectArgs(pathArg, ['path']),
      when,
      hidden: true,
      run: tell(async (a) => {
        const { task, root } = await worktree();
        const path = absolutePath(root, rel(a));
        const template = config.snapshot?.config.editor?.command?.trim();
        // 設定があれば、そのタスクのターミナルの新しいタブで動かす（PATH が通り、nvim なども使える）。無ければ既定のアプリ
        if (template) ui.pendingTerminal = { taskId: task.id, command: editorCommand(template, path), keepPanels: true };
        else await ports.desktop.openPath(path, false);
      }),
    }),
    commands.register({
      id: 'explorer.reveal',
      title: 'Finder で表示',
      args: objectArgs(pathArg, ['path']),
      when,
      hidden: true,
      run: tell(async (a) => ports.desktop.openPath(absolutePath((await worktree()).root, rel(a)), true)),
    }),
    commands.register({
      id: 'explorer.copyPath',
      title: 'パスをコピー',
      args: objectArgs(pathArg, ['path']),
      when,
      hidden: true,
      run: tell(async (a) => {
        await navigator.clipboard.writeText(absolutePath((await worktree()).root, rel(a)));
        ui.notice = 'パスをコピーしました';
      }),
    }),
    commands.register({
      id: 'explorer.copyRelativePath',
      title: '相対パスをコピー',
      args: objectArgs(pathArg, ['path']),
      hidden: true,
      run: tell(async (a) => {
        await navigator.clipboard.writeText(rel(a));
        ui.notice = '相対パスをコピーしました';
      }),
    }),
    commands.register({
      id: 'explorer.newFile',
      title: '新しいファイル…',
      args: objectArgs(dirArg),
      when,
      hidden: true,
      run: tell(async (a) => (ui.dialog = { kind: 'explorerName', task: (await worktree()).task.id, mode: 'newFile', path: rel(a) })),
    }),
    commands.register({
      id: 'explorer.newFolder',
      title: '新しいフォルダ…',
      args: objectArgs(dirArg),
      when,
      hidden: true,
      run: tell(async (a) => (ui.dialog = { kind: 'explorerName', task: (await worktree()).task.id, mode: 'newFolder', path: rel(a) })),
    }),
    commands.register({
      id: 'explorer.rename',
      title: '名前の変更…',
      args: objectArgs(pathArg, ['path']),
      when,
      hidden: true,
      run: tell(async (a) => (ui.dialog = { kind: 'explorerName', task: (await worktree()).task.id, mode: 'rename', path: rel(a) })),
    }),
    commands.register({
      id: 'explorer.confirmTrash',
      title: 'ゴミ箱に移す…',
      args: objectArgs(pathArg, ['path']),
      when,
      hidden: true,
      run: tell(async (a) => {
        const { root } = await worktree();
        if (rel(a)) ui.dialog = { kind: 'explorerTrash', path: absolutePath(root, rel(a)) };
      }),
    }),
  ];
  return () => offs.forEach((off) => off());
}
