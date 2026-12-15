import { getContext, setContext } from 'svelte';
import type { Ports } from '../ports';
import type { CommandRegistry } from './commands';
import type { ConfigStore } from './stores/config.svelte';
import type { SessionStore } from './stores/sessions.svelte';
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
  ui: UiStore;
  windows: WindowStore;
}

const KEY = Symbol('asterism-app');

export const provideApp = (app: AppContext) => setContext(KEY, app);
export const useApp = () => getContext<AppContext>(KEY);
