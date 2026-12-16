import type { Schedule } from '../domain/config/types.gen';
import { scheduleDecision, scheduleLabel } from '../domain/schedule-due';
import { slugify } from '../domain/slug';
import type { TaskLaunch } from '../domain/task';
import { LAUNCHED_PANEL_PREFIX } from '../domain/terminal-saved';
import { dateStamp, expandTemplate } from '../domain/template';
import { launchAgent } from './agent-launch';
import type { AppContext } from './context';
import { createTask } from './create-task';

const KEY = 'asterism.schedules.lastRun';
/** 予定を確かめる間隔 */
const TICK_MS = 30_000;
type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;
type App = Pick<AppContext, 'ports' | 'tasks' | 'ui' | 'inbox'>;

/**
 * 定期実行を 1 回動かす: プロジェクトに新しいタスク（ワークツリー）を作り、そのターミナルでエージェントに指示を実行させる
 * （CLI の agent.launch と同じ起動。タブはそのタスクを開いたときに出る）。
 */
export async function runSchedule(app: App, s: Schedule, now = new Date()): Promise<void> {
  const repo = app.tasks.repos.find((r) => r.name === s.project);
  if (!repo) throw new Error(`プロジェクト ${s.project} がありません`);
  const hhmm = `${String(now.getHours()).padStart(2, '0')}${String(now.getMinutes()).padStart(2, '0')}`;
  const slug = `${slugify(s.name) || 'scheduled'}-${dateStamp(now)}-${hhmm}`;
  const wt = (await app.ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name })).config.worktree;
  const vars = { repo: repo.name, slug, agent: s.agent, date: dateStamp(now), issue: '' };
  const git = repo.git !== false;
  const launch: TaskLaunch = {
    branch: git ? expandTemplate(wt.branch_template, vars) : '',
    worktreeName: git ? expandTemplate(wt.name_template, vars) : '',
    location: git ? expandTemplate(wt.root, vars) : '',
    model: null,
    effort: null,
    permission: 'normal',
    prompt: s.prompt,
    issue: null,
    mode: 'terminal',
  };
  const title = `${s.name}（${now.getMonth() + 1}/${now.getDate()} ${hhmm.slice(0, 2)}:${hhmm.slice(2)}）`;
  const task = await createTask(app, repo, title, s.agent, launch, slug);
  await launchAgent(app, { task: task.id, panel: `${LAUNCHED_PANEL_PREFIX}${Date.now()}-s`, agent: s.agent, prompt: s.prompt });
}

/** 前回いつ実行したか（定期実行の ID ごと）。画面の保存に置く */
export function readLastRuns(storage: KeyValueStore): Record<string, number> {
  try {
    const v = JSON.parse(storage.getItem(KEY) ?? '{}');
    return v && typeof v === 'object' ? (v as Record<string, number>) : {};
  } catch {
    return {};
  }
}

/**
 * 定期実行を見張る（メインのウィンドウで 1 つだけ。アプリを開いている間だけ動く）。
 * 時刻を過ぎた直後なら実行し、大きく遅れていたら（アプリを閉じていた）実行せずに受信箱に知らせる。戻り値で止める。
 * 設定はグローバルのもの（タスクやリポジトリを開いているかで変わらないように）を読む。
 */
export function startScheduler(app: App, storage: KeyValueStore): () => void {
  const last = readLastRuns(storage);
  const save = () => storage.setItem(KEY, JSON.stringify(last));
  const tick = async () => {
    const list = (await app.ports.config.snapshot({}).catch(() => null))?.config.schedules.list ?? [];
    const now = Date.now();
    for (const s of list) {
      // 足したばかりで ID が空のもの・止めているものは数えない
      if (!s.id || !s.enabled) continue;
      // 初めて見たものは、今から数え始める（足した瞬間に動かさない）
      if (last[s.id] === undefined) {
        last[s.id] = now;
        save();
        continue;
      }
      const d = scheduleDecision(s, now, last[s.id]);
      if (!d) continue;
      last[s.id] = now;
      save();
      if (d === 'missed') app.inbox.add('missed', '', `${s.name}（${scheduleLabel(s)}）`);
      else void runSchedule(app, s).catch((e) => app.inbox.add('error', '', `定期実行 ${s.name}: ${e instanceof Error ? e.message : String(e)}`));
    }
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
