import type { TerminalAgentState } from './terminal-agent.ts';

/** 受信箱の 1 件: 自分が対応する必要があるもの（承認待ち・作業の完了・失敗・実行しなかった定期実行・前回までのクラッシュ）。 */
export interface InboxItem {
  id: string;
  kind: 'approval' | 'done' | 'error' | 'missed' | 'crash';
  /** そのタスク（押すと移る） */
  task: string;
  /** 一言（承認待ちの中身など） */
  detail: string;
  /** UNIX 時刻のミリ秒 */
  at: number;
  read: boolean;
}

export const INBOX_LABEL: Record<InboxItem['kind'], string> = {
  approval: '承認待ち',
  done: '作業が終わりました',
  error: '失敗しました',
  missed: '定期実行をしませんでした',
  crash: 'クラッシュを記録しました（押すとフォルダを開く）',
};

/**
 * ターミナルのエージェントの状態の変わり目から、受信箱に入れるものを作る（入れないなら null）:
 * 承認待ちになった → 承認待ち、作業中から入力待ちになった → 作業の完了
 */
export function inboxFromAgent(before: TerminalAgentState | null, after: TerminalAgentState | null): Pick<InboxItem, 'kind' | 'detail'> | null {
  if (after?.state === 'waiting' && before?.state !== 'waiting') return { kind: 'approval', detail: after.message ?? '' };
  if (after?.state === 'idle' && before?.state === 'working') return { kind: 'done', detail: '' };
  return null;
}

/** 新しいものを先頭に足し、多すぎる古いものを捨てる */
export function pushInbox(items: InboxItem[], item: InboxItem, max = 200): InboxItem[] {
  return [item, ...items].slice(0, max);
}
