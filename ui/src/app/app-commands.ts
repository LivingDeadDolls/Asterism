import { APPROVAL_WHEN } from '../domain/approval';
import { objectArgs } from '../domain/command';
import { scheduleProblem } from '../domain/schedule-due';
import { visibleApproval } from './approval-visible';
import type { AppContext } from './context';
import { runScheduleNow } from './scheduler';

const approvalArgs = objectArgs({
  session: { type: 'string', description: 'セッション（タスクの ID かサイドチャット）。省略すると開いているタスク' },
  request: { type: 'string', description: '承認待ちの ID。省略すると一番古いもの' },
});

/**
 * 画面全体のコマンド（どの feature にも属さないもの）を登録する。戻り値で外す。
 * 画面の部品に属するコマンド（タブを開くなど）は、その部品が自分で登録する。
 */
export function registerAppCommands(app: AppContext): () => void {
  const { commands, ui, tasks, sessions, windows, files, config } = app;
  const offs = [
    commands.register({
      id: 'settings.open',
      title: '設定を開く',
      args: objectArgs({ category: { type: 'string', description: '最初に表示するカテゴリ（例: keybindings）' } }),
      run: (a) => ui.openSettings((a.category as string | undefined) ?? null),
    }),
    commands.register({
      id: 'appearance.colorTheme',
      title: '配色テーマを選択',
      args: objectArgs({ theme: { type: 'string', description: 'themes/<名前>.toml の名前。空にすると組み込みの配色' } }, ['theme']),
      argChoices: { theme: () => [{ value: '', title: '組み込みの配色' }, ...ui.themes.map((t) => ({ value: t.id, title: t.label ?? t.id }))] },
      // グローバルの階層に書く（VS Code の配色テーマと同じく、ふだんはどこでも同じ見た目にするため）
      run: (a) => config.set('global', ['appearance', 'color_theme'], a.theme ? a.theme : null),
    }),
    // 設定プロファイル（グローバル階層のファイルの切り替え。エージェントやターミナルの profiles とは別物）
    commands.register({
      id: 'configProfile.use',
      title: '設定プロファイルを切り替える',
      args: objectArgs({ name: { type: 'string', description: 'default（config.toml）か profiles/<名前>.toml の名前' } }, ['name']),
      argChoices: { name: () => (config.profiles?.names ?? []).map((n) => ({ value: n, title: n })) },
      run: (a) => config.useProfile(String(a.name)),
    }),
    commands.register({
      id: 'configProfile.bindRepo',
      title: 'プロジェクトにプロファイルを関連付ける',
      args: objectArgs({ name: { type: 'string', description: '設定プロファイルの名前。空にすると関連付けを解除' } }, ['name']),
      argChoices: { name: () => [{ value: '', title: 'なし' }, ...(config.profiles?.names ?? []).map((n) => ({ value: n, title: n }))] },
      when: 'activeTask',
      run: (a) => config.bindProfile(a.name ? String(a.name) : null),
    }),
    commands.register({
      id: 'configProfile.export',
      title: '設定プロファイルを TOML でコピー',
      args: objectArgs({ name: { type: 'string', description: '設定プロファイルの名前' } }, ['name']),
      argChoices: { name: () => (config.profiles?.names ?? []).map((n) => ({ value: n, title: n })) },
      run: async (a) => navigator.clipboard.writeText(await config.exportProfile(String(a.name))),
    }),
    // 定期実行を今すぐ実行する（設定の「定期実行」の「今すぐ実行」と同じ。既定のキーは付けない）
    commands.register({
      id: 'schedule.runNow',
      title: '定期実行を今すぐ開始',
      args: objectArgs({ id: { type: 'string', description: '定期実行の ID（schedules.list の id）' } }, ['id']),
      argChoices: { id: () => (config.snapshot?.config.schedules.list ?? []).map((s) => ({ value: s.id, title: s.name })) },
      when: '!taskWindow',
      run: async (a) => {
        const list = config.snapshot?.config.schedules.list ?? [];
        const s = list.find((x) => x.id === a.id);
        if (!s) throw new Error(`定期実行 ${String(a.id)} がありません`);
        // 設定の画面で「動きません」と出すもの（ID の重複・指示が空など）は、パレットからも動かさない
        const problem = scheduleProblem(s, tasks.repos.map((r) => r.name), list.map((x) => x.id));
        if (problem) throw new Error(`定期実行 ${s.name || s.id} を実行できません: ${problem}`);
        await runScheduleNow(app, localStorage, s);
      },
    }),
    commands.register({ id: 'palette.commands', title: 'コマンドパレットを開く', run: () => (ui.palette = 'commands') }),
    // Quick Open（既定のキーは付けない。利用者が keybindings で決める）
    commands.register({ id: 'palette.files', title: 'ファイルに移動…', when: 'activeTask', run: () => (ui.palette = 'files') }),
    commands.register({ id: 'palette.tasks', title: 'タスクを切り替える…', when: '!taskWindow', run: () => (ui.palette = 'tasks') }),
    commands.register({
      id: 'settings.openFile',
      title: '設定ファイルを開く',
      args: objectArgs({
        layer: {
          type: 'string',
          oneOf: [
            { const: 'global', title: 'グローバル' },
            { const: 'repo', title: 'プロジェクト' },
            { const: 'task', title: 'タスク' },
          ],
          description: '階層。省略するとグローバル',
        },
      }),
      run: (a) => config.open((a.layer as 'global' | 'repo' | 'task' | undefined) ?? 'global'),
    }),
    commands.register({
      id: 'task.focus',
      title: 'タスクを開く',
      args: objectArgs({
        index: { type: 'integer', minimum: 1, description: '未対応のタスクの番号（⌘1〜⌘9）' },
        task: { type: 'string', description: 'タスクの ID（index より優先）' },
      }),
      when: '!taskWindow',
      hidden: true, // パレットからはタスクの切り替え（⌘P）で選ぶ
      run: (a) => {
        const id = (a.task as string | undefined) ?? tasks.openTasks[Number(a.index) - 1]?.id;
        if (id) return windows.select(id);
      },
    }),
    commands.register({
      id: 'approval.allow',
      title: '承認待ちの操作を許可',
      args: approvalArgs,
      when: APPROVAL_WHEN,
      run: (a) => resolve(a, true),
    }),
    commands.register({
      id: 'approval.deny',
      title: '承認待ちの操作を拒否',
      args: approvalArgs,
      when: APPROVAL_WHEN,
      run: (a) => resolve(a, false),
    }),
    commands.register({
      id: 'file.open',
      title: 'ファイルを開く',
      args: objectArgs(
        {
          path: { type: 'string', description: 'ワークツリーからの相対パス' },
          line: { type: 'integer', minimum: 1, description: '行（1 から）' },
        },
        ['path'],
      ),
      // 開く先は差し替えられる（app/file-openers.ts）。今の既定は Diff タブ
      run: (a) => files.open({ path: String(a.path), line: typeof a.line === 'number' ? a.line : undefined }),
    }),
  ];

  function resolve(a: Record<string, unknown>, allow: boolean) {
    const session = (a.session as string | undefined) ?? tasks.activeId;
    if (!session) return;
    // キーからは ID が来ない: 画面に見えているカードの承認要求に答える（見えていなければ答えない。見ていない承認を通さない）
    const request = typeof a.request === 'string' ? a.request : visibleApproval(document.activeElement?.closest('[data-chat]') ?? document, session);
    if (request) sessions.resolve(session, request, allow);
  }

  return () => offs.forEach((off) => off());
}
