import type { ReviewNote } from './review-notes.ts';
import type { ConfigContext } from './config/snapshot';
import type { Issue } from './issue';
import type { PullRequest } from './pr';

export interface RepoRef {
  name: string;
  /** 設定のリポジトリ階層（`<root>/.asterism.toml`）を読むためのパス */
  root?: string;
  /** git で管理されているか。調べていない・調べられないときは undefined */
  git?: boolean;
  /** 今のブランチ名（git のときだけ） */
  branch?: string;
}

export type TaskStatus = 'idle' | 'running' | 'waiting' | 'done' | 'error';

export const EFFORTS = ['low', 'medium', 'high', 'xhigh', 'max'] as const;
export type Effort = (typeof EFFORTS)[number];
/** 設定の「既定のエフォート」の選択肢と同じ名前（crates/asterism-config の agents.rs） */
export const EFFORT_LABELS: Record<Effort, string> = { low: '低い', medium: '標準', high: '高い', xhigh: '非常に高い', max: '最大' };

/** タスク作成で決めた起動の条件。null は「既定」（エージェント側に任せる） */
export interface TaskLaunch {
  branch: string;
  worktreeName: string;
  /** ワークツリーを置くディレクトリ */
  location: string;
  model: string | null;
  effort: Effort | null;
  /** normal は確認あり（承認モードは設定に従う）、full は全許可 */
  permission: 'normal' | 'full';
  prompt: string;
  issue: number | null;
  /** chat はチャットで、terminal はエージェントの CLI をターミナルで動かす */
  mode: 'chat' | 'terminal';
  /** ブランチとワークツリーを「あとで作る」タスク（作るまではリポジトリ本体で、ファイルを書き換えずに調査する） */
  deferred?: boolean;
  /**
   * 作成の途中（権限と調査のルールをまだ書いていない）。チャットを自動で始めない
   * （始めると、選んだ権限より上の階層の設定で動く）。書けたら外す。書けなければ残り、利用者が送ったときに始まる
   */
  preparing?: boolean;
}

export interface Task {
  id: string;
  repo: RepoRef;
  slug: string;
  title: string;
  agent: string;
  /** タスク作成のポップアップで作ったときだけある */
  launch?: TaskLaunch;
  /** repo はタスクではなく、ワークツリーを作らずにリポジトリのフォルダそのもので作業するもの */
  kind?: 'task' | 'repo';
  /** このタスクが対応する Issue（Issue から作ったときなど） */
  issues?: Issue[];
  /** 最後に読んだ・作った PR（付帯情報に保存したもの。起動し直してもカードに出す。K63） */
  pr?: PullRequest;
  /** 差分の行に書いたメモ（まだエージェントに送っていないもの） */
  reviewNotes?: ReviewNote[];
}

/**
 * core に保存する画面の付帯情報（`task.add` の `meta`、`task.list` で戻る）。core は中身を見ない。
 * 推測: worktree・session の責務の crate ができたら、launch はそちらの型に移す。
 */
export interface TaskMeta {
  agent?: string;
  launch?: TaskLaunch;
  issues?: Issue[];
  pr?: PullRequest;
  /** 差分の行に書いたメモ（まだエージェントに送っていないもの） */
  reviewNotes?: ReviewNote[];
}

/**
 * core から戻った付帯情報を読む。CLI などから何でも入りうるので、形が合わないものは捨てる
 * （launch は全部の項目がそろっているときだけ使う。欠けていると、起動のときに読む所で落ちるため）。
 */
export function readTaskMeta(raw: unknown): TaskMeta {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {};
  const m = raw as Record<string, unknown>;
  const l = m.launch as Record<string, unknown> | undefined;
  const str = (v: unknown) => typeof v === 'string';
  const launchOk =
    !!l &&
    ['branch', 'worktreeName', 'location', 'prompt'].every((k) => str(l[k])) &&
    (l.mode === 'chat' || l.mode === 'terminal') &&
    (l.permission === 'normal' || l.permission === 'full') &&
    (l.model === null || str(l.model)) &&
    (l.effort === null || (EFFORTS as readonly unknown[]).includes(l.effort)) &&
    (l.issue === null || typeof l.issue === 'number') &&
    (l.deferred === undefined || typeof l.deferred === 'boolean') &&
    (l.preparing === undefined || typeof l.preparing === 'boolean');
  return {
    agent: str(m.agent) ? (m.agent as string) : undefined,
    launch: launchOk ? (l as unknown as TaskLaunch) : undefined,
    // 要素も確かめる（null などが混ざると、一覧の行を描くところで例外になる）
    issues: Array.isArray(m.issues) ? (m.issues as unknown[]).filter(isIssue) : undefined,
    pr: readPr(m.pr),
    reviewNotes: Array.isArray(m.reviewNotes) ? (m.reviewNotes as unknown[]).filter(isReviewNote) : undefined,
  };
}

/** 番号のある Issue か（CLI の task.add は title を省いて書けるので、番号だけを確かめる） */
function isIssue(v: unknown): v is Issue {
  const i = v as Record<string, unknown> | null;
  return !!i && typeof i === 'object' && typeof i.number === 'number';
}

function isReviewNote(v: unknown): v is ReviewNote {
  const n = v as Record<string, unknown> | null;
  return !!n && typeof n === 'object' && ['id', 'path', 'excerpt', 'text'].every((k) => typeof n[k] === 'string') && typeof n.line === 'number' && (n.side === 'new' || n.side === 'old');
}

function readPr(v: unknown): PullRequest | undefined {
  const p = v as Partial<PullRequest> | null;
  const ok = !!p && typeof p.number === 'number' && typeof p.url === 'string' && ['open', 'draft', 'merged', 'closed'].includes(String(p.state));
  return ok ? (p as PullRequest) : undefined;
}

/** リポジトリそのものを作業場所として開くときの ID（タスクの ID と重ならない）。 */
export const repoWorkspaceId = (repo: RepoRef) => `${repo.name}/@repo`;

export function configContextOf(task: Task | undefined): ConfigContext {
  if (!task) return {};
  // リポジトリそのものにはタスクの階層の設定はない
  return { repoRoot: task.repo.root, repoName: task.repo.name, task: task.kind === 'repo' ? undefined : task.slug, agent: task.agent };
}

