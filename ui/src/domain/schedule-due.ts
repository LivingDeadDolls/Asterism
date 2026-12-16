import type { Schedule, Weekday } from './config/types.gen';

/** 時刻を過ぎてからこの間に見つけたものは実行する。これより遅れたもの（アプリを閉じていた・眠っていた）は「実行しなかった」 */
export const RUN_GRACE_MS = 2 * 60 * 1000;

const WEEKDAYS: Weekday[] = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];

/** その定期実行の、now 以前で一番新しい予定の時刻（ミリ秒）。間隔のものは前回からの間隔。無ければ null */
export function latestOccurrence(s: Schedule, now: number, lastRun: number): number | null {
  if (s.interval_minutes) {
    const at = lastRun + s.interval_minutes * 60_000;
    return at <= now ? at : null;
  }
  const m = /^(\d{2}):(\d{2})$/.exec(s.time ?? '');
  if (!m) return null;
  for (let back = 0; back < 8; back++) {
    const d = new Date(now);
    d.setDate(d.getDate() - back);
    d.setHours(Number(m[1]), Number(m[2]), 0, 0);
    const days = s.days ?? [];
    if (d.getTime() <= now && (!days.length || days.includes(WEEKDAYS[d.getDay()]))) return d.getTime();
  }
  return null;
}

/**
 * 今どうするか: run（実行する）・missed（時刻を大きく過ぎていたので実行せず、受信箱に知らせる）・null（何もしない）。
 * lastRun は前回実行した（か、数え始めた）時刻。止めているものは何もしない
 */
export function scheduleDecision(s: Schedule, now: number, lastRun: number): 'run' | 'missed' | null {
  if (s.enabled === false) return null;
  const at = latestOccurrence(s, now, lastRun);
  if (at === null || at <= lastRun) return null;
  return now - at <= RUN_GRACE_MS ? 'run' : 'missed';
}

/** 一覧に出す予定の説明（例: 「毎日 09:30」「月・水 18:00」「30 分ごと」） */
export function scheduleLabel(s: Schedule): string {
  if (s.interval_minutes) return `${s.interval_minutes} 分ごと`;
  const names: Record<Weekday, string> = { mon: '月', tue: '火', wed: '水', thu: '木', fri: '金', sat: '土', sun: '日' };
  const days = s.days?.length ? s.days.map((d) => names[d]).join('・') : '毎日';
  return `${days} ${s.time ?? '--:--'}`;
}
