import type { ConversationRow } from '../domain/conversation-rows.ts';
import type { AgentLaunchSpec } from '../domain/agent-launch.ts';
import type { Task } from '../domain/task.ts';

/** バックエンドの会話の受け口に届くもの（src-tauri の agent_attach）。全セッション分が 1 本で届く。 */
export type ConversationMessage =
  | { type: 'row'; session: string; seq: number; kind: string; entry: unknown }
  | { type: 'chunk'; session: string; kind: 'agent' | 'thought'; text: string }
  | { type: 'status'; session: string; running: boolean; exited: boolean };

export type { AgentLaunchSpec } from '../domain/agent-launch.ts';

/** バックエンド（core の asterism-session）が持つ、エージェントとの会話。画面は付けて写すだけ。 */
export interface ConversationPort {
  /** このウィンドウの受け口を付ける（全セッション分）。戻り値で外す */
  attach(onMessage: (m: ConversationMessage) => void): Promise<() => void>;
  /** 記録の行 */
  events(session: string): Promise<ConversationRow[]>;
  /** その会話で答えを待っている権限の番号（番号はアプリの中で一意。会話をまたいで重ならない） */
  pending(session: string): Promise<number[]>;
  /** 会話を始める（動いていれば何もしない）。作業フォルダはタスクのワークツリー。前の会話があれば session/load で戻す */
  start(task: Task, agent: AgentLaunchSpec): Promise<{ started: boolean; skippedEnv: string[] }>;
  send(session: string, text: string): Promise<void>;
  /** 今のターンを止める（ACP の session/cancel。会話は続く） */
  cancel(session: string): Promise<void>;
  /** 止める（動いていなければ何もしない）。ワークツリーを消す前に、その中で動いているエージェントを止めるため */
  stop(session: string): Promise<void>;
  answer(id: number, allow: boolean): Promise<void>;
}
