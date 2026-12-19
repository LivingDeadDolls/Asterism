import type { Decision, PermissionRequest } from './approval';
import type { FileDiff } from './diff';

/** ACP の session/update をタイムライン用に整えたもの。 */
export type SessionEvent =
  | { type: 'user'; id: string; text: string }
  | { type: 'message'; id: string; text: string }
  | { type: 'thought'; id: string; text: string }
  | {
      type: 'tool';
      id: string;
      kind: string;
      title: string;
      status: 'running' | 'done' | 'failed';
      diff?: FileDiff;
    }
  | {
      type: 'permission';
      id: string;
      request: PermissionRequest;
      decision?: Decision;
      /** 最終的な答え。undefined なら承認待ち */
      outcome?: 'allowed' | 'denied';
      /** 人が答えたか、ルール・モードで自動に答えたか */
      by?: 'user' | 'auto';
    }
  | { type: 'turn_end'; id: string }
  | { type: 'error'; id: string; text: string }
  /** 会話は続く知らせ（選んだモデルを当てられなかったなど）。タスクの状態は変えない */
  | { type: 'notice'; id: string; text: string };

/** エージェントが送ってくる生のイベント（判定前）。 */
export type AgentEmission =
  | { type: 'message_chunk'; text: string }
  | { type: 'thought_chunk'; text: string }
  | { type: 'tool_start'; toolId: string; kind: string; title: string; diff?: FileDiff }
  | { type: 'tool_end'; toolId: string; ok: boolean }
  | { type: 'permission'; requestId: string; request: PermissionRequest }
  | { type: 'turn_end' }
  | { type: 'error'; text: string }
  | { type: 'notice'; text: string };
