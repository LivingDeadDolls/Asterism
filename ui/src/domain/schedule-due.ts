import { slugify } from './slug.ts';
import { dateStamp } from './template.ts';
import type { Schedule, Weekday } from './config/types.gen';

/** 時刻を過ぎてからこの間に見つけたものは実行する。これより遅れたもの（アプリを閉じていた・眠っていた）は「実行しなかった」 */
export const RUN_GRACE_MS = 2 * 60 * 1000;
/** 見張りの間がこれより開いたら、その間はアプリが止まっていた（閉じていた・眠っていた）とみなす */
export const MAX_TICK_GAP_MS = 10 * 60 * 1000;

const WEEKDAYS: Weekday[] = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];
/** HH:MM（00:00〜23:59）。スキーマの pattern、Rust の schedule_check.rs と同じ */
const TIME = /^([01][0-9]|2[0-3]):([0-5][0-9])$/;

/** その定期実行の、now 以前で一番新しい予定の時刻（ミリ秒）。間隔のものは前回からの間隔。無ければ null */
export function latestOccurrence(s: Schedule, now: number, lastRun: number): number | null {
  if (s.interval_minutes) {
    const at = lastRun + s.interval_minutes * 60_000;
    return at <= now ? at : null;
  }
  const m = TIME.exec(s.time ?? '');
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
 * lastRun は前回実行した（か、数え始めた）時刻。prevTick はこのアプリの前の見張りの時刻（起動して初めてなら null）。
 * 止めているものは何もしない
 */
export function scheduleDecision(s: Schedule, now: number, lastRun: number, prevTick: number | null = null): 'run' | 'missed' | null {
  if (s.enabled === false) return null;
  const at = latestOccurrence(s, now, lastRun);
  if (at === null || at <= lastRun) return null;
  // 前の見張りからの間が短ければ、その時刻にもアプリは動いていた（タイマーが遅れただけ）ので実行する
  if (prevTick !== null && at > prevTick && now - prevTick <= MAX_TICK_GAP_MS) return 'run';
  return now - at <= RUN_GRACE_MS ? 'run' : 'missed';
}

/** 一覧に出す予定の説明（例: 「毎日 09:30」「月・水 18:00」「30 分ごと」） */
export function scheduleLabel(s: Schedule): string {
  if (s.interval_minutes) return `${s.interval_minutes} 分ごと`;
  const names: Record<Weekday, string> = { mon: '月', tue: '火', wed: '水', thu: '木', fri: '金', sat: '土', sun: '日' };
  const days = s.days?.length ? s.days.map((d) => names[d]).join('・') : '毎日';
  return `${days} ${s.time ?? '--:--'}`;
}

/**
 * 黙って動かない理由（設定の一覧に出す）。動くなら null。
 * projects はサイドバーのプロジェクトのフォルダの名前、ids は同じ一覧の ID（重複を見る）
 */
export function scheduleProblem(s: Schedule, projects: string[], ids: string[]): string | null {
  if (!s.id) return 'id を指定してください';
  // スキーマの制約（英数字・-・_、5 分以上）は読み込みでは確かめないので、ここで止める（1 分ごとに動き続けないように）
  if (!/^[A-Za-z0-9_-]+$/.test(s.id)) return `id「${s.id}」は英数字・-・_ で指定してください`;
  if (s.interval_minutes !== undefined && s.interval_minutes !== null && s.interval_minutes < 5) return 'interval_minutes は 5 分以上にしてください';
  if (ids.filter((i) => i === s.id).length > 1) return `id「${s.id}」が重複しています`;
  // 次の 2 つは Rust の schedule_check.rs（読み込みの警告）と同じ判定。画面は空にした欄を消すので、空の時刻は書いていないものとみなす
  if (s.time && s.interval_minutes !== undefined && s.interval_minutes !== null) return 'time と interval_minutes はどちらか一方だけを指定してください';
  if (s.time && !TIME.test(s.time)) return 'time は 00:00〜23:59 の HH:MM で指定してください';
  if (!s.interval_minutes && !s.time) return 'time（HH:MM）か interval_minutes を指定してください';
  if (!projects.includes(s.project)) return `プロジェクト「${s.project}」が見つかりません（フォルダ名: ${projects.join('・') || 'なし'}）`;
  if (!s.prompt.trim()) return 'prompt（指示）が空です';
  if (!s.agent.trim()) return 'agent（エージェント）が空です';
  return null;
}

/**
 * 定期実行で作るタスクの slug（ブランチ名・ワークツリー名のもと）。日時の分を先に取ってから ID を短くする
 * （ID が長いと、全体を切ったときに日時が消え、毎回同じ名前になってぶつかるため）
 */
export function scheduleSlug(id: string, now: Date): string {
  const hhmm = `${String(now.getHours()).padStart(2, '0')}${String(now.getMinutes()).padStart(2, '0')}`;
  const head = slugify(id).slice(0, 30).replace(/-+$/, '') || 'schedule';
  // `daily_check` と `daily-check` のように、変えると同じになる別の ID がぶつからないように
  const mark = head === id ? '' : `-${shortHash(id)}`;
  return `${head}${mark}-${dateStamp(now)}-${hhmm}`;
}

/** 文字列の短い印（英数字 4 文字。暗号の用途ではない） */
function shortHash(s: string): string {
  let h = 5381;
  for (const c of s) h = ((h * 33) ^ c.codePointAt(0)!) >>> 0;
  return h.toString(36).slice(-4).padStart(4, '0');
}
