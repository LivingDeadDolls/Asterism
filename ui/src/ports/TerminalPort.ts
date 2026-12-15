import type { Task } from '../domain/task';

export interface TerminalSession {
  write(data: string): void;
  close(): void;
}

/** worktree ごとのシェル（PTY）。 */
export interface TerminalPort {
  open(task: Task, onData: (data: string) => void): TerminalSession;
}
