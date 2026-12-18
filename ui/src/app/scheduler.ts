import type { Schedule } from '../domain/config/types.gen';
import { scheduleDecision, scheduleLabel, scheduleProblem } from '../domain/schedule-due.ts';
import type { AppContext } from './context';
import { runSchedule } from './run-schedule.ts';

const KEY = 'asterism.schedules.lastRun';
/** 予定を確かめる間隔 */
const TICK_MS = 30_000;
type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;
type App = Pick<AppContext, 'ports' | 'tasks' | 'ui' | 'inbox'>;

/** 前回いつ実行したか（定期実行の ID ごと）。画面の保存に置く */
export function readLastRuns(storage: KeyValueStore): Record<string, number> {
  // プロトタイプの無い辞書にする（ID が constructor・__proto__ などでも、継承したものと取り違えないように）
  const out: Record<string, number> = Object.create(null);
  try {
    const v: unknown = JSON.parse(storage.getItem(KEY) ?? '{}');
    if (v && typeof v === 'object') for (const [k, t] of Object.entries(v)) if (typeof t === 'number') out[k] = t;
  } catch {
    // 読めなければ空（全部を今から数え始める）
  }
  return out;
}

/**
 * 定期実行を見張る（メインのウィンドウで 1 つだけ。アプリを開いている間だけ動く）。
 * 時刻を過ぎた直後なら実行し、大きく遅れていたら（アプリを閉じていた）実行せずに受信箱に知らせる。戻り値で止める。
 * 設定はグローバルのもの（タスクやリポジトリを開いているかで変わらないように）を読む。
 */
export function startScheduler(app: App, storage: KeyValueStore): () => void {
  let prevTick: number | null = null;
  const tick = async () => {
    const list = (await app.ports.config.snapshot({}).catch(() => null))?.config.schedules.list ?? [];
    // 設定を読んだ後に読み直す（読んでいる間に「今すぐ実行」が書いた時刻を、古い時刻で上書きしないように）
    const last = readLastRuns(storage);
    const save = () => storage.setItem(KEY, JSON.stringify(last));
    const now = Date.now();
    const ids = list.map((s) => s.id);
    const projects = app.tasks.repos.map((r) => r.name);
    for (const s of list) {
      // 止めている間は前回の時刻を忘れる（戻したときに、止めていた間の分を「しませんでした」にせず、今から数え始める）
      if (s.enabled === false && s.id in last) {
        delete last[s.id];
        save();
      }
      // 止めているもの・設定の画面で「動きません」と出しているもの（ID が空・重複、指示が空など）は数えない
      if (s.enabled === false || scheduleProblem(s, projects, ids)) continue;
      // 初めて見たものは、今から数え始める（足した瞬間に動かさない）
      if (last[s.id] === undefined) {
        last[s.id] = now;
        save();
        continue;
      }
      const d = scheduleDecision(s, now, last[s.id], prevTick);
      if (!d) continue;
      last[s.id] = now;
      save();
      if (d === 'missed') app.inbox.add('missed', '', `${s.name}（${scheduleLabel(s)}）`);
      else void runSchedule(app, s).catch((e) => app.inbox.add('error', '', `定期実行 ${s.name}: ${e instanceof Error ? e.message : String(e)}`));
    }
    prevTick = now;
  };
  void tick();
  const timer = setInterval(() => void tick(), TICK_MS);
  return () => clearInterval(timer);
}

/** 今すぐ実行する（設定の「今すぐ実行」）。前回の時刻も今にする */
export async function runScheduleNow(app: App, storage: KeyValueStore, s: Schedule): Promise<void> {
  const last = readLastRuns(storage);
  last[s.id] = Date.now();
  storage.setItem(KEY, JSON.stringify(last));
  await runSchedule(app, s);
}
