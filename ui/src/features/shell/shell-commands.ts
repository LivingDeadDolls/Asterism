import type { AppContext } from '../../app/context';
import type { RightView } from '../../app/stores/ui.svelte';
import { objectArgs } from '../../domain/command';
import { checkForUpdate } from '../../app/update-check';

export const RIGHT_VIEWS: { id: RightView; title: string }[] = [
  { id: 'explorer', title: 'エクスプローラー' },
  { id: 'scm', title: 'ソース管理' },
  { id: 'search', title: '検索' },
  { id: 'sessions', title: 'セッション' },
  { id: 'ports', title: 'ポート' },
  { id: 'sidechat', title: 'サイドチャット' },
  { id: 'subagents', title: 'サブエージェント' },
];

/** 画面の枠（サイドバーと右パネルの開閉・右パネルの表示）のコマンド。戻り値で外す。 */
export function registerShellCommands(app: AppContext): () => void {
  const { commands, ui } = app;
  const offs = [
    commands.register({
      id: 'sidebar.toggle',
      title: 'サイドバーの表示を切り替え',
      when: '!taskWindow',
      run: () => (ui.sidebarOpen = !ui.sidebarOpen),
    }),
    commands.register({ id: 'rightPanel.toggle', title: '右パネルの表示を切り替え', run: () => (ui.rightPanelOpen = !ui.rightPanelOpen) }),
    // 受信箱とエージェントの一覧は、サイドバーを閉じていても出ているアクティビティバーから開く（タスク専用の別ウィンドウには無い）
    commands.register({ id: 'inbox.open', title: '受信箱を開く', when: '!taskWindow', run: () => (ui.inboxOpen = true) }),
    commands.register({ id: 'agents.open', title: 'エージェントの一覧を開く', when: '!taskWindow', run: () => (ui.agentsOpen = true) }),
    commands.register({ id: 'app.checkUpdate', title: 'アップデートを確認…', run: () => void checkForUpdate(app, true).then((m) => m && (ui.notice = m)) }),
    commands.register({ id: 'crashes.open', title: 'クラッシュレポートのフォルダを開く', run: () => void app.ports.desktop.openCrashes().catch((e) => (ui.notice = `フォルダを開けません: ${e}`)) }),
    commands.register({
      id: 'rightPanel.show',
      title: '右パネルを表示',
      args: objectArgs(
        { view: { type: 'string', oneOf: RIGHT_VIEWS.map((v) => ({ const: v.id, title: v.title })), description: '表示するビュー' } },
        ['view'],
      ),
      run: (a) => {
        if (!RIGHT_VIEWS.some((v) => v.id === a.view)) return;
        ui.rightView = a.view as RightView;
        ui.rightPanelOpen = true;
      },
    }),
  ];
  return () => offs.forEach((off) => off());
}
