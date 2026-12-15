import { AskAlwaysApprovalAdapter } from '../adapters/browser/AskAlwaysApprovalAdapter';
import { CoreLayoutAdapter } from '../adapters/core/CoreLayoutAdapter';
import { CoreTaskInfoAdapter } from '../adapters/core/CoreTaskInfoAdapter';
import { CoreTerminalAdapter } from '../adapters/core/CoreTerminalAdapter';
import { CoreWorktreeAdapter } from '../adapters/core/CoreWorktreeAdapter';
import { CoreProjectAdapter } from '../adapters/core/CoreProjectAdapter';
import { StaticConfigAdapter } from '../adapters/browser/StaticConfigAdapter';
import { NoFolderPickerAdapter } from '../adapters/browser/NoFolderPickerAdapter';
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
import { TauriDemoRepoAdapter } from '../adapters/tauri/TauriDemoRepoAdapter';
import { TauriFolderPickerAdapter } from '../adapters/tauri/TauriFolderPickerAdapter';
import { TauriRepoGitAdapter } from '../adapters/tauri/TauriRepoGitAdapter';
import { TauriRepoIconAdapter } from '../adapters/tauri/TauriRepoIconAdapter';
import { TauriThemeAdapter } from '../adapters/tauri/TauriThemeAdapter';
import { resolvePath } from '../adapters/tauri/resolve-path';
import { attachTerminal } from '../adapters/tauri/terminal-attach';
import { TauriTrashAdapter } from '../adapters/tauri/TauriTrashAdapter';
import { TauriWindowAdapter } from '../adapters/tauri/TauriWindowAdapter';
import { isTauri } from '../adapters/tauri/isTauri';
import type { Ports } from '../ports';

/**
 * どの adapter を使うかを決める唯一の場所。
 * モックでは設定と承認の判定だけが本物（Tauri）で、エージェント・Diff・ターミナルは偽物。
 */
export function createPorts(): Ports {
  const tauri = isTauri();
  const repos = tauri ? new TauriDemoRepoAdapter() : new StaticRepoAdapter();
  const core = tauri ? new TauriCoreAdapter() : new FakeCoreAdapter();
  // ワークツリーはアプリでは本物（core → git）。ブラウザは偽物（消したことを覚えるだけ）
  const worktrees = tauri ? new CoreWorktreeAdapter(core, resolvePath) : null;
  return {
    config: tauri ? new TauriConfigAdapter() : new StaticConfigAdapter(),
    core,
    approval: tauri ? new TauriApprovalAdapter() : new AskAlwaysApprovalAdapter(),
    tasks: new FakeTaskAdapter(repos),
    agent: new FakeAgentAdapter(),
    conversations: null,
    diff: new FakeDiffAdapter(),
    terminal: worktrees ? new CoreTerminalAdapter(core, worktrees, attachTerminal) : new EchoTerminalAdapter(),
    // アプリでは core に保存する（再起動しても残る）。ブラウザは今までどおり localStorage
    layoutState: tauri ? new CoreLayoutAdapter(core, localStorage) : new LocalStorageLayoutAdapter(),
    repoIcon: tauri ? new TauriRepoIconAdapter() : new NoRepoIconAdapter(),
    themes: tauri ? new TauriThemeAdapter() : new SampleThemeAdapter(),
    files: new FakeFileTreeAdapter(),
    scm: new FakeScmAdapter(),
    subagents: new FakeSubagentAdapter(),
    taskInfo: worktrees ? new CoreTaskInfoAdapter(worktrees) : new FakeTaskInfoAdapter(),
    issues: new FakeIssueAdapter(),
    folderPicker: tauri ? new TauriFolderPickerAdapter() : new NoFolderPickerAdapter(),
    // アプリでは core に持たせる（再起動しても残る）。ブラウザは偽の core がメモリなので、今までどおり localStorage
    projects: tauri ? new CoreProjectAdapter(core, repos, localStorage) : new LocalStorageProjectAdapter(repos),
    trash: tauri ? new TauriTrashAdapter() : new NoTrashAdapter(),
    repoGit: tauri ? new TauriRepoGitAdapter() : new UnknownRepoGitAdapter(),
    worktrees: worktrees ?? new FakeWorktreeAdapter(),
    windows: tauri ? new TauriWindowAdapter() : new BrowserWindowAdapter(),
  };
}
