import type { AppContext } from '../../app/context';
import { UiStore } from '../../app/stores/ui.svelte';
import { objectArgs, type CommandArgs } from '../../domain/command';
import { configContextOf } from '../../domain/task';

const projectArg = { project: { type: 'string', description: 'プロジェクト名。省略すると今開いているタスクのプロジェクト' } };
const taskArg = { task: { type: 'string', description: 'タスクの ID。省略すると今開いているタスク' } };

/**
 * サイドバー（プロジェクトとタスクのカード）の操作をコマンドにして登録する。戻り値で外す。
 * サイドバーを閉じていても・別ウィンドウでも使えるよう、Shell から登録する。確認のダイアログは ui.dialog で頼む。
 */
export function registerSidebarCommands(app: AppContext): () => void {
  const { commands, tasks, ui, ports, config, sessions, windows } = app;

  const repoOf = (a: CommandArgs) => {
    const name = (a.project as string | undefined) ?? tasks.active?.repo.name;
    return tasks.repos.find((r) => r.name === name);
  };
  const taskOf = (a: CommandArgs) => tasks.byId((a.task as string | undefined) ?? tasks.activeId ?? '');

  const offs = [
    commands.register({
      id: 'project.addFromFolder',
      title: 'プロジェクトを追加（フォルダを選ぶ）',
      when: '!taskWindow',
      run: async () => {
        if (!ports.folderPicker.available) return;
        const root = await ports.folderPicker.pick('追加するプロジェクトのフォルダ');
        if (!root) return;
        const git = await tasks.checkGit(root);
        if (git === false) ui.dialog = { kind: 'notGit', root };
        else await tasks.addRepo(root, git);
      },
    }),
    commands.register({
      id: 'project.openWorkspace',
      title: 'プロジェクトのフォルダそのもので作業する',
      args: objectArgs(projectArg),
      run: (a) => {
        const repo = repoOf(a);
        if (!repo) return;
        const { workspace, created } = tasks.focusRepo(repo, config.snapshot?.config.agents.default ?? 'claude');
        if (created) sessions.startRepo(workspace);
      },
    }),
    commands.register({
      id: 'project.toggleTasks',
      title: 'プロジェクトのタスク一覧を開く・閉じる',
      args: objectArgs({ ...projectArg, open: { type: 'boolean', description: '省略すると入れ替える' } }),
      when: '!taskWindow',
      run: (a) => {
        const repo = repoOf(a);
        // collapsedRepos は「閉じている」一覧なので、open の逆を入れる
        if (repo) ui.collapsedRepos = UiStore.toggle(ui.collapsedRepos, repo.name, a.open === undefined ? undefined : !a.open);
      },
    }),
    commands.register({
      id: 'project.toggleDoneTasks',
      title: '「対応済み」の中を開く・閉じる',
      args: objectArgs(projectArg),
      when: '!taskWindow',
      run: (a) => {
        const repo = repoOf(a);
        if (repo) ui.doneToggledRepos = UiStore.toggle(ui.doneToggledRepos, repo.name);
      },
    }),
    commands.register({
      id: 'project.openConfig',
      title: 'プロジェクトの設定ファイルを開く',
      args: objectArgs(projectArg),
      run: (a) => {
        const repo = repoOf(a);
        if (repo?.root) return ports.config.open('repo', { repoRoot: repo.root, repoName: repo.name });
      },
    }),
    commands.register({
      id: 'project.openSettings',
      title: 'プロジェクトの設定を開く（書き込む階層はそのリポジトリ）',
      args: objectArgs(projectArg),
      run: (a) => {
        const repo = repoOf(a);
        if (repo?.root) ui.openSettings('project', repo);
      },
    }),
    commands.register({
      id: 'project.gitInit',
      title: 'プロジェクトを git で管理し始める（git init）',
      args: objectArgs(projectArg),
      run: (a) => {
        const repo = repoOf(a);
        if (repo && repo.git === false && tasks.gitAvailable) return tasks.initGit(repo);
      },
    }),
    commands.register({
      id: 'project.confirmRemove',
      title: 'プロジェクトを削除…',
      args: objectArgs(projectArg),
      when: '!taskWindow',
      run: (a) => {
        const repo = repoOf(a);
        if (repo) ui.dialog = { kind: 'removeProject', project: repo.name };
      },
    }),
    commands.register({
      id: 'task.new',
      title: 'タスクを作る…',
      args: objectArgs(projectArg),
      when: '!taskWindow',
      run: (a) => {
        const repo = repoOf(a) ?? tasks.repos[0];
        if (!repo) return;
        ui.collapsedRepos = UiStore.toggle(ui.collapsedRepos, repo.name, false);
        ui.dialog = { kind: 'newTask', project: repo.name };
      },
    }),
    commands.register({
      id: 'task.createWorktree',
      title: 'ブランチとワークツリーを作る…（調査から始めたタスク）',
      args: objectArgs(taskArg),
      when: 'activeTask && taskDeferred',
      run: (a) => {
        const task = taskOf(a);
        if (task?.launch?.deferred) ui.dialog = { kind: 'createWorktree', task: task.id };
      },
    }),
    commands.register({
      id: 'task.confirmDone',
      title: 'タスクを対応済みにする…（片付けを選ぶ）',
      args: objectArgs(taskArg),
      when: 'activeTask && taskKind == task && !taskDone',
      run: async (a) => {
        const task = taskOf(a);
        if (!task || task.kind === 'repo' || tasks.isDone(task.id)) return;
        // 片付けの提案は設定 worktree.cleanup に従う（このタスクの階層の上書きまで見る）。片付けるものがあるときだけ確認を出す
        const cleanup = task.repo.git === false ? 'never' : (await ports.config.snapshot(configContextOf(task))).config.worktree.cleanup;
        const s = cleanup === 'never' ? null : await ports.worktrees.status(task);
        if (s && (s.worktreeExists || s.branchExists)) ui.dialog = { kind: 'markDone', task: task.id, status: s, preselect: cleanup === 'auto' };
        else await tasks.setDone(task.id, true);
      },
    }),
    commands.register({
      id: 'task.openInNewWindow',
      title: 'タスクを新しいウィンドウで開く',
      args: objectArgs(taskArg),
      when: 'activeTask && taskKind == task && !taskWindow',
      run: (a) => {
        const task = taskOf(a);
        if (task && task.kind !== 'repo') return windows.open(task);
      },
    }),
    commands.register({
      id: 'sidebar.focusSearch',
      title: 'プロジェクト・タスクを検索',
      when: '!taskWindow',
      run: () => {
        ui.leftOpen = true;
        // サイドバーを開いた直後は検索欄がまだないので、描画を待つ
        requestAnimationFrame(() => document.querySelector<HTMLInputElement>('input[aria-label="プロジェクト・タスクを検索"]')?.focus());
      },
    }),
  ];
  return () => offs.forEach((off) => off());
}
