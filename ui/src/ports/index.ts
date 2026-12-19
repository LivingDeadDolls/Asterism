import type { AgentPort } from './AgentPort';
import type { ApprovalPort } from './ApprovalPort';
import type { ConfigPort } from './ConfigPort';
import type { ConversationPort } from './ConversationPort';
import type { CorePort } from './CorePort';
import type { DesktopPort } from './DesktopPort';
import type { CodexHookTrustPort } from './CodexHookTrustPort';
import type { UpdatePort } from './UpdatePort';
import type { DiffPort } from './DiffPort';
import type { PreviewPort } from './PreviewPort';
import type { FileTreePort } from './FileTreePort';
import type { FolderPickerPort } from './FolderPickerPort';
import type { IssuePort } from './IssuePort';
import type { LayoutStatePort } from './LayoutStatePort';
import type { ProjectPort } from './ProjectPort';
import type { RepoGitPort } from './RepoGitPort';
import type { RepoIconPort } from './RepoIconPort';
import type { ScmPort } from './ScmPort';
import type { SubagentPort } from './SubagentPort';
import type { TaskInfoPort } from './TaskInfoPort';
import type { TaskPort } from './TaskPort';
import type { WorktreePort } from './WorktreePort';
import type { TerminalPort } from './TerminalPort';
import type { ThemePort } from './ThemePort';
import type { TrashPort } from './TrashPort';
import type { TranslucencyPort } from './TranslucencyPort';
import type { WindowPort } from './WindowPort';

/** アプリが外の世界とやり取りする口の一式。実装は app/composition.ts が選ぶ。 */
export interface Ports {
  config: ConfigPort;
  core: CorePort;
  approval: ApprovalPort;
  tasks: TaskPort;
  agent: AgentPort;
  /** 本物のエージェントとの会話（アプリだけ）。無ければ、どのタスクも偽のエージェント（agent）で動かす */
  conversations: ConversationPort | null;
  diff: DiffPort;
  terminal: TerminalPort;
  /** Preview タブ（アプリでは子 WebView） */
  preview: PreviewPort;
  layoutState: LayoutStatePort;
  repoIcon: RepoIconPort;
  themes: ThemePort;
  /** ウィンドウの半透明と背景画像（appearance.translucency） */
  translucency: TranslucencyPort;
  files: FileTreePort;
  scm: ScmPort;
  subagents: SubagentPort;
  taskInfo: TaskInfoPort;
  issues: IssuePort;
  folderPicker: FolderPickerPort;
  projects: ProjectPort;
  trash: TrashPort;
  repoGit: RepoGitPort;
  worktrees: WorktreePort;
  windows: WindowPort;
  desktop: DesktopPort;
  updates: UpdatePort;
  /** Codex のフックの信頼の印（アプリだけ。ブラウザは出さない） */
  codexHookTrust: CodexHookTrustPort;
}
