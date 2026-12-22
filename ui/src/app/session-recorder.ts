import type { CorePort } from '../ports/CorePort';

/** 会話の記録の 1 行（core の `session.append` の rows）。 */
export interface LogRow {
  kind: 'user' | 'emit' | 'resolve';
  entry: unknown;
}

/** 書くのを待つ長さ。エージェントの出力は細かく速いので、まとめて書く */
const FLUSH_MS = 300;

/**
 * 会話の記録を core（asterism-session）に追記する。行はセッションごとにためて、少し待ってまとめて送る。
 */
// shortcut: 送る前にアプリを閉じると、最後の 0.3 秒の行は残らない。困ったら閉じる前に flush する
export class SessionRecorder {
  private readonly core: CorePort;
  private readonly buffers = new Map<string, LogRow[]>();
  private timer: ReturnType<typeof setTimeout> | null = null;

  constructor(core: CorePort) {
    this.core = core;
  }

  record(session: string, kind: LogRow['kind'], entry: unknown) {
    const rows = this.buffers.get(session) ?? [];
    // 中身はその時点の写し（あとで書き換わる Svelte の状態を送らないように）
    rows.push({ kind, entry: JSON.parse(JSON.stringify(entry)) });
    this.buffers.set(session, rows);
    this.timer ??= setTimeout(() => void this.flush(), FLUSH_MS);
  }

  async flush() {
    this.timer = null;
    const batches = [...this.buffers];
    this.buffers.clear();
    for (const [session, rows] of batches) {
      await this.core.run('session.append', { session, rows }).catch((e) => console.error('会話の記録を保存できない', e));
    }
  }
}
