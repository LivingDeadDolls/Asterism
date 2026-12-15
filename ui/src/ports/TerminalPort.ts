import type { Task } from '../domain/task';

export interface TerminalSession {
  write(data: string): void;
  close(): void;
  /** シェルの中で何か（エージェントの CLI やコマンド）が動いている途中か。閉じる前の確認に使う */
  busy(): boolean;
}

export interface TerminalOptions {
  /** terminal.profiles のキー（zsh / bash / tmux など） */
  profile?: string;
  /** 起動直後に実行するコマンド（エージェントの CLI をターミナルで動かすとき） */
  command?: string;
}

/** worktree ごとのシェル（PTY）。 */
export interface TerminalPort {
  open(task: Task, onData: (data: string) => void, opts?: TerminalOptions): TerminalSession;
}
