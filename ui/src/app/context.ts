import { getContext, setContext } from 'svelte';
import type { Ports } from '../ports';
import type { CommandRegistry } from './commands';
import type { FileOpeners } from './file-openers';
import type { ConfigStore } from './stores/config.svelte';
import type { PrStore } from './stores/prs.svelte';
import type { SessionStore } from './stores/sessions.svelte';
import type { InboxStore } from './stores/inbox.svelte';
import type { InstalledCliStore } from './stores/installed-cli.svelte';
import type { ReviewNotesStore } from './stores/review-notes.svelte';
import type { TerminalAgentStore } from './stores/terminal-agents.svelte';
import type { TaskStore } from './stores/tasks.svelte';
import type { UiStore } from './stores/ui.svelte';
import type { WindowStore } from './stores/windows.svelte';

/** 画面（features）が使ってよいものの一式。adapter は直接見せない。 */
export interface AppContext {
  ports: Ports;
  config: ConfigStore;
  tasks: TaskStore;
  sessions: SessionStore;
  commands: CommandRegistry;
  /** file.open の開く先 */
  files: FileOpeners;
  ui: UiStore;
  windows: WindowStore;
  /** タスクごとの PR（カードに出す） */
  prs: PrStore;
  /** ターミナルで動くエージェントの TUI の状態（カードに出す） */
  agents: TerminalAgentStore;
  /** この PC のターミナルから起動できる CLI（⌄ の列に出すか） */
  installed: InstalledCliStore;
  /** 差分の行に書いたメモ（タスクごと） */
  reviewNotes: ReviewNotesStore;
  /** 受信箱（承認待ち・作業の完了など、自分が対応する必要があるもの） */
  inbox: InboxStore;
}

const KEY = Symbol('asterism-app');

export const provideApp = (app: AppContext) => setContext(KEY, app);
export const useApp = () => getContext<AppContext>(KEY);
