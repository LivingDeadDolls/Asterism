import { AskAlwaysApprovalAdapter } from '../adapters/browser/AskAlwaysApprovalAdapter';
import { CoreDiffAdapter } from '../adapters/core/CoreDiffAdapter';
import { CoreFileTreeAdapter } from '../adapters/core/CoreFileTreeAdapter';
import { CoreConversationAdapter } from '../adapters/core/CoreConversationAdapter';
import { CoreLayoutAdapter } from '../adapters/core/CoreLayoutAdapter';
import { CoreTaskInfoAdapter } from '../adapters/core/CoreTaskInfoAdapter';
import { CoreTerminalAdapter } from '../adapters/core/CoreTerminalAdapter';
import { CoreWorktreeAdapter } from '../adapters/core/CoreWorktreeAdapter';
import { CoreIssueAdapter } from '../adapters/core/CoreIssueAdapter';
import { CoreProjectAdapter } from '../adapters/core/CoreProjectAdapter';
import { CoreScmAdapter } from '../adapters/core/CoreScmAdapter';
import { StaticConfigAdapter } from '../adapters/browser/StaticConfigAdapter';
import { NoFolderPickerAdapter } from '../adapters/browser/NoFolderPickerAdapter';
import { NoPreviewAdapter } from '../adapters/browser/NoPreviewAdapter';
import { NoRepoIconAdapter } from '../adapters/browser/NoRepoIconAdapter';
import { SampleThemeAdapter } from '../adapters/browser/SampleThemeAdapter';
import { NoTrashAdapter } from '../adapters/browser/NoTrashAdapter';
import { StaticRepoAdapter } from '../adapters/browser/StaticRepoAdapter';
import { BrowserWindowAdapter } from '../adapters/browser/BrowserWindowAdapter';
import { UnknownRepoGitAdapter } from '../adapters/browser/UnknownRepoGitAdapter';
import { EchoTerminalAdapter } from '../adapters/fake/EchoTerminalAdapter';
import { FakeAgentAdapter } from '../adapters/fake/FakeAgentAdapter';
import { FakeCoreAdapter } from '../adapters/fake/FakeCoreAdapter';
import { FakeDiffAdapter } from '../adapters/fake/FakeDiffAdapter';
import { FakeFileTreeAdapter } from '../adapters/fake/FakeFileTreeAdapter';
import { FakeIssueAdapter } from '../adapters/fake/FakeIssueAdapter';
import { FakeScmAdapter } from '../adapters/fake/FakeScmAdapter';
import { FakeSubagentAdapter } from '../adapters/fake/FakeSubagentAdapter';
import { FakeTaskAdapter } from '../adapters/fake/FakeTaskAdapter';
import { FakeTaskInfoAdapter } from '../adapters/fake/FakeTaskInfoAdapter';
import { FakeWorktreeAdapter } from '../adapters/fake/FakeWorktreeAdapter';
import { LocalStorageLayoutAdapter } from '../adapters/local/LocalStorageLayoutAdapter';
import { LocalStorageProjectAdapter } from '../adapters/local/LocalStorageProjectAdapter';
import { TauriApprovalAdapter } from '../adapters/tauri/TauriApprovalAdapter';
import { TauriConfigAdapter } from '../adapters/tauri/TauriConfigAdapter';
import { TauriCoreAdapter } from '../adapters/tauri/TauriCoreAdapter';
import { TauriFolderPickerAdapter } from '../adapters/tauri/TauriFolderPickerAdapter';
import { TauriPreviewAdapter } from '../adapters/tauri/TauriPreviewAdapter';
import { TauriRepoGitAdapter } from '../adapters/tauri/TauriRepoGitAdapter';
import { TauriRepoIconAdapter } from '../adapters/tauri/TauriRepoIconAdapter';
import { TauriThemeAdapter } from '../adapters/tauri/TauriThemeAdapter';
import { TauriTranslucencyAdapter } from '../adapters/tauri/TauriTranslucencyAdapter';
import { NoTranslucencyAdapter } from '../adapters/browser/NoTranslucencyAdapter';
import { resolvePath } from '../adapters/tauri/resolve-path';
import { attachConversations } from '../adapters/tauri/agent-attach';
import { attachTerminal } from '../adapters/tauri/terminal-attach';
import { listenTerminalAgents } from '../adapters/tauri/terminal-agents-listen';
import { listenTerminalSubagents } from '../adapters/tauri/terminal-subagents-listen';
import { CoreSubagentAdapter } from '../adapters/core/CoreSubagentAdapter';
import { listenAgentLaunch } from '../adapters/tauri/agent-launch-listen';
import { TauriTrashAdapter } from '../adapters/tauri/TauriTrashAdapter';
import { TauriDesktopAdapter } from '../adapters/tauri/TauriDesktopAdapter';
import { BrowserDesktopAdapter } from '../adapters/browser/BrowserDesktopAdapter';
import { TauriUpdateAdapter } from '../adapters/tauri/TauriUpdateAdapter';
import { NoUpdateAdapter } from '../adapters/browser/NoUpdateAdapter';
import { TauriWindowAdapter } from '../adapters/tauri/TauriWindowAdapter';
import { TauriCodexHookTrustAdapter } from '../adapters/tauri/TauriCodexHookTrustAdapter';
import { isTauri } from '../adapters/tauri/isTauri';
import type { Ports } from '../ports';
import type { RepoPort } from '../ports/RepoPort';

/**
 * どの adapter を使うかを決める唯一の場所。
 * アプリ（Tauri）では設定・承認・ワークツリー・ターミナル・タスク作成で作ったタスクの会話と差分・ソース管理・ファイル一覧（ワークツリーを持つタスクとプロジェクトそのもの）が本物。見本のタスクの会話・差分などは偽物。
 */
export function createPorts(): Ports {
  const tauri = isTauri();
  // 最初から入っている見本のプロジェクトとタスクは、ブラウザ（画面の確認用）だけ。アプリでは自分で足したプロジェクトだけを出す
  const repos: RepoPort = tauri ? { list: async () => [] } : new StaticRepoAdapter();
  const repoGit = tauri ? new TauriRepoGitAdapter() : new UnknownRepoGitAdapter();
  const core = tauri ? new TauriCoreAdapter() : new FakeCoreAdapter();
  // ワークツリーはアプリでは本物（core → git）。ブラウザは偽物（消したことを覚えるだけ）
  const worktrees = tauri ? new CoreWorktreeAdapter(core, resolvePath) : null;
  const terminal = worktrees ? new CoreTerminalAdapter(core, worktrees, attachTerminal, listenTerminalAgents, listenAgentLaunch) : null;
  return {
    config: tauri ? new TauriConfigAdapter() : new StaticConfigAdapter(),
    core,
    approval: tauri ? new TauriApprovalAdapter() : new AskAlwaysApprovalAdapter(),
    tasks: new FakeTaskAdapter(repos),
    agent: new FakeAgentAdapter(),
    // アプリでは、タスク作成で作ったチャットのタスクを本物のエージェント（core → ACP）で動かす。作業フォルダはターミナルと同じ規則
    conversations: terminal ? new CoreConversationAdapter(core, (t) => terminal.cwd(t), attachConversations) : null,
    // アプリでは、ワークツリーを持つタスクとプロジェクトそのもの（リポジトリ本体）の差分・ソース管理・ファイル一覧は本物（core → git）。見本のタスクは偽のまま
    diff: worktrees ? new CoreDiffAdapter(core, worktrees, new FakeDiffAdapter()) : new FakeDiffAdapter(),
    terminal: terminal ?? new EchoTerminalAdapter(),
    preview: tauri ? new TauriPreviewAdapter() : new NoPreviewAdapter(),
    // アプリでは core に保存する（再起動しても残る）。ブラウザは今までどおり localStorage
    layoutState: tauri ? new CoreLayoutAdapter(core, localStorage) : new LocalStorageLayoutAdapter(),
    repoIcon: tauri ? new TauriRepoIconAdapter() : new NoRepoIconAdapter(),
    themes: tauri ? new TauriThemeAdapter() : new SampleThemeAdapter(),
    translucency: tauri ? new TauriTranslucencyAdapter() : new NoTranslucencyAdapter(),
    files: worktrees ? new CoreFileTreeAdapter(core, worktrees, new FakeFileTreeAdapter()) : new FakeFileTreeAdapter(),
    scm: worktrees ? new CoreScmAdapter(core, worktrees, new FakeScmAdapter()) : new FakeScmAdapter(),
    // アプリでは、タスクのターミナルで動く Claude Code のサブエージェント（core がフックで覚えたもの）。ブラウザは見本のまま
    subagents: tauri ? new CoreSubagentAdapter(core, listenTerminalSubagents) : new FakeSubagentAdapter(),
    taskInfo: worktrees ? new CoreTaskInfoAdapter(worktrees, repoGit) : new FakeTaskInfoAdapter(),
    // アプリでは GitHub から読む（gh。利用者の gh auth login の認証）
    issues: tauri ? new CoreIssueAdapter(core) : new FakeIssueAdapter(),
    folderPicker: tauri ? new TauriFolderPickerAdapter() : new NoFolderPickerAdapter(),
    // アプリでは core に持たせる（再起動しても残る）。ブラウザは偽の core がメモリなので、今までどおり localStorage
    projects: tauri ? new CoreProjectAdapter(core, repos, localStorage) : new LocalStorageProjectAdapter(repos),
    trash: tauri ? new TauriTrashAdapter() : new NoTrashAdapter(),
    desktop: tauri ? new TauriDesktopAdapter() : new BrowserDesktopAdapter(),
    updates: tauri ? new TauriUpdateAdapter() : new NoUpdateAdapter(),
    codexHookTrust: tauri ? new TauriCodexHookTrustAdapter() : { trust: async () => null },
    repoGit,
    worktrees: worktrees ?? new FakeWorktreeAdapter(),
    windows: tauri ? new TauriWindowAdapter() : new BrowserWindowAdapter(),
  };
}
