import type { Schedule } from '../domain/config/types.gen';
import { scheduleSlug } from '../domain/schedule-due.ts';
import type { TaskLaunch } from '../domain/task';
import { LAUNCHED_PANEL_PREFIX } from '../domain/terminal-saved.ts';
import { dateStamp, expandTemplate } from '../domain/template.ts';
import { launchableProfile, launchAgent } from './agent-launch.ts';
import type { AppContext } from './context';
import { createTask } from './create-task.ts';

type App = Pick<AppContext, 'ports' | 'tasks' | 'ui' | 'inbox'>;

/**
 * 定期実行を 1 回動かす: プロジェクトに新しいタスク（ワークツリー）を作り、そのターミナルでエージェントに指示を実行させる
 * （CLI の agent.launch と同じ起動。タブはそのタスクを開いたときに出る）。
 */
export async function runSchedule(app: App, s: Schedule, now = new Date()): Promise<void> {
  const repo = app.tasks.repos.find((r) => r.name === s.project);
  if (!repo) throw new Error(`プロジェクト ${s.project} がありません`);
  const hhmm = `${String(now.getHours()).padStart(2, '0')}${String(now.getMinutes()).padStart(2, '0')}`;
  // 名前は日本語のことが多い（slug にすると空になり、同じ時刻の予定どうしでぶつかる）ので、英数字に限った ID から作る
  const slug = scheduleSlug(s.id, now);
  const cfg = (await app.ports.config.snapshot({ repoRoot: repo.root, repoName: repo.name })).config;
  // 起動できないエージェントなら、タスクとワークツリーを作る前に断る（実行のたびに空のタスクが増えないように）
  launchableProfile(cfg.agents.profiles, s.agent);
  const wt = cfg.worktree;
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
  // 裏で作るので、作業中のタスクから画面を切り替えない（作ったことは受信箱と一覧で分かる）
  const task = await createTask(app, repo, title, s.agent, launch, slug, undefined, false);
  await launchAgent(app, { task: task.id, panel: `${LAUNCHED_PANEL_PREFIX}${Date.now()}-s`, agent: s.agent, prompt: s.prompt }, task);
}
