import type { AppContext } from '../../app/context';
import type { RightView } from '../../app/stores/ui.svelte';
import { objectArgs } from '../../domain/command';
import { checkForUpdate } from '../../app/update-check';

export const RIGHT_VIEWS: { id: RightView; title: string }[] = [
  { id: 'explorer', title: 'エクスプローラー' },
  { id: 'scm', title: 'ソース管理' },
  { id: 'search', title: '検索（ファイルの中身）' },
  { id: 'sessions', title: 'セッション（エージェントの履歴）' },
  { id: 'ports', title: 'ポート（ターミナルで起動したサーバー）' },
  { id: 'sidechat', title: 'サイドチャット' },
  { id: 'subagents', title: 'サブエージェント' },
];

/** 画面の枠（サイドバーと右パネルの開閉・右パネルの表示）のコマンド。戻り値で外す。 */
export function registerShellCommands(app: AppContext): () => void {
  const { commands, ui } = app;
  const offs = [
    commands.register({
      id: 'sidebar.toggle',
      title: 'サイドバーを開く・閉じる',
      when: '!taskWindow',
      run: () => (ui.leftOpen = !ui.leftOpen),
    }),
    commands.register({ id: 'rightPanel.toggle', title: '右パネルを開く・閉じる', run: () => (ui.rightOpen = !ui.rightOpen) }),
    // 受信箱はサイドバーの上にあるので、閉じていたら開く
    commands.register({ id: 'inbox.open', title: '受信箱を開く', when: '!taskWindow', run: () => ((ui.leftOpen = true), (ui.inboxOpen = true)) }),
    commands.register({ id: 'agents.open', title: 'エージェントの一覧を開く', when: '!taskWindow', run: () => ((ui.leftOpen = true), (ui.agentsOpen = true)) }),
    commands.register({ id: 'app.checkUpdate', title: '新しい版を確かめる', run: () => void checkForUpdate(app, true).then((m) => m && (ui.notice = m)) }),
    commands.register({ id: 'crashes.open', title: 'クラッシュの記録（crashes/）のフォルダを開く', run: () => void app.ports.desktop.openCrashes().catch((e) => (ui.notice = `開けません: ${e}`)) }),
    commands.register({
      id: 'rightPanel.show',
      title: '右パネルの表示を切り替える',
      args: objectArgs(
        { view: { type: 'string', oneOf: RIGHT_VIEWS.map((v) => ({ const: v.id, title: v.title })), description: '出す表示' } },
        ['view'],
      ),
      run: (a) => {
        if (!RIGHT_VIEWS.some((v) => v.id === a.view)) return;
        ui.rightView = a.view as RightView;
        ui.rightOpen = true;
      },
    }),
  ];
  return () => offs.forEach((off) => off());
}
