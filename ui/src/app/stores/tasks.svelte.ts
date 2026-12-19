import type { Cleanup, TaskSummary, TaskView } from '../../domain/core-event';
import { slugify } from '../../domain/slug';
import { readTaskMeta, repoWorkspaceId, type RepoRef, type Task, type TaskLaunch, type TaskMeta } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { ProjectPort } from '../../ports/ProjectPort';
import type { RepoGitPort } from '../../ports/RepoGitPort';
import type { TaskPort } from '../../ports/TaskPort';

/**
 * プロジェクト（リポジトリ）とタスクの一覧。タスクのないプロジェクトも並べる。
 * タスクの並び順と対応済みは core（asterism-task）が持ち、ここはその写し。変更はコマンドで core に頼み、
 * core のイベントが来たら `task.list` を取り直して丸ごと置き換える（全ウィンドウが同じ道で更新される）。
 * エージェント・起動の条件・Issue などの付帯情報は、まだ画面だけが持つ（`details`）。
 * プロジェクトそのものを作業場所として開いたときは、タスクと同じ形（kind: 'repo'）で repoWorkspaces に持つ。
 */
export class TaskStore {
  repos = $state<RepoRef[]>([]);
  /** core の写し: タスクの並び */
  private order = $state<(TaskSummary & { meta?: unknown })[]>([]);
  /** core の写し: 対応済みにしたタスクの ID（サイドバーの一覧から外し、プロジェクトの ⋯ の「対応済み」に出す） */
  doneIds = $state<string[]>([]);
  /** 画面だけが持つ付帯情報（ID で引く） */
  private details = $state<Record<string, Task>>({});
  /** サイドバーのタスク行に並ぶタスク（一覧にないプロジェクトのものは出さない） */
  list = $derived(this.order.map((s) => this.compose(s)).filter((t): t is Task => !!t));
  /** プロジェクトそのものの作業場所（開いたものだけ） */
  repoWorkspaces = $state<Task[]>([]);
  activeId = $state<string | null>(null);
  active = $derived(this.byId(this.activeId ?? ''));
  /** この PC で git が使えるか（git init を勧めてよいか）。 */
  gitAvailable = $state(false);
  /** タスクごとに、ワークツリーとの関連付けが変わるたびに増やす（CLI の worktree.attach でも）。情報の欄とソース管理が場所を読み直す */
  worktreeEpochs = $state<Record<string, number>>({});
  /** 対応済みではないタスク（⌘1〜⌘9 の番号はこの順に付く） */
  openTasks = $derived(this.list.filter((t) => !this.doneIds.includes(t.id)));

  private seq = 0;
  private stop: (() => void) | null = null;

  constructor(
    private readonly port: TaskPort,
    private readonly projects: ProjectPort,
    private readonly git: RepoGitPort,
    private readonly core: CorePort,
    private readonly defaultAgent: () => string,
  ) {}

  async init() {
    const [repos, known] = await Promise.all([this.projects.list(), this.port.list()]);
    this.repos = repos;
    this.details = Object.fromEntries(known.map((t) => [t.id, t]));
    this.stop ??= this.core.onEvent((e) => {
      if (e.type === 'worktreeChanged') this.worktreeEpochs[e.task] = (this.worktreeEpochs[e.task] ?? 0) + 1;
      void (e.type === 'projectsChanged' ? this.syncRepos() : this.refresh());
    });
    // 手持ちのタスクを core に載せる（知らないものだけが足される。ウィンドウごとに呼んでも並びと対応済みは変わらない）
    await this.core.run('task.seed', { tasks: known.map(summaryOf) });
    await this.refresh();
    this.activeId ??= this.openTasks[0]?.id ?? null;
    // git かどうかとブランチ名は毎回フォルダを見て決める（あとから git init・ブランチの切り替えがあるため）
    await Promise.all([...this.repos.map((r) => this.refreshGit(r)), this.git.available().then((ok) => (this.gitAvailable = ok))]);
  }

  dispose() {
    this.stop?.();
    this.stop = null;
  }

  /** core から並びと対応済みを取り直す。追い越された古い応答は捨てる。 */
  async refresh() {
    const n = ++this.seq;
    const views = (await this.core.run('task.list', {})) as TaskView[];
    if (n !== this.seq) return;
    this.order = views.map(({ id, project, title, meta }) => ({ id, project, title, meta }));
    this.doneIds = views.filter((v) => v.done).map((v) => v.id);
    // 開いていたタスクが消された（task.remove）なら、先頭のタスクを開く
    if (this.activeId && !this.byId(this.activeId)) this.activeId = this.openTasks[0]?.id ?? null;
  }

  /**
   * core のタスクに付帯情報を付ける。デモのタスクは fixture（`details`）、画面で作ったタスクは core に保存した `meta` から。
   * CLI などから足された付帯情報のないタスクは既定値で組み立てる。
   */
  private compose(s: TaskSummary & { meta?: unknown }): Task | undefined {
    const repo = this.repos.find((r) => r.name === s.project);
    if (!repo) return undefined;
    if (this.details[s.id]) return this.details[s.id];
    const meta = readTaskMeta(s.meta);
    return {
      id: s.id,
      repo,
      slug: s.id.slice(s.project.length + 1),
      title: s.title,
      agent: meta.agent ?? this.defaultAgent(),
      launch: meta.launch,
      issues: meta.issues,
      pr: meta.pr,
      reviewNotes: meta.reviewNotes,
    };
  }

  /** プロジェクトの git の状態（git かどうか・今のブランチ）を調べ直す。 */
  async refreshGit(repo: RepoRef) {
    const target = this.repos.find((r) => r.name === repo.name) ?? repo;
    target.git = await this.checkGit(target.root);
    target.branch = target.git && target.root ? ((await this.git.branch(target.root)) ?? undefined) : undefined;
  }

  /** プロジェクトのフォルダで git init し、git の印を外す。 */
  async initGit(repo: RepoRef) {
    if (!repo.root) return;
    // 最初のコミットだけ失敗しても git にはなっているので、状態は必ず取り直す
    try {
      await this.git.init(repo.root);
    } finally {
      await this.refreshGit(repo);
    }
  }

  /** フォルダが git で管理されているか（null は分からない）。 */
  async checkGit(root: string | undefined): Promise<boolean | undefined> {
    return root ? ((await this.git.isGit(root)) ?? undefined) : undefined;
  }

  /** フォルダをプロジェクトとして足す（すでにあれば何もしない）。git かどうかは呼び出し側で調べた値を渡す。 */
  async addRepo(root: string, git: boolean | undefined): Promise<RepoRef> {
    const repo: RepoRef = { ...(await this.projects.add(root)), git };
    if (!this.repos.some((r) => r.name === repo.name)) this.repos.push(repo);
    if (git) await this.refreshGit(repo);
    return repo;
  }

  /**
   * プロジェクトの一覧を取り直す（別のウィンドウや CLI で足した・外したとき）。今ある RepoRef は git の状態ごと使い回し、
   * 新しく見えたものだけ git の状態を調べる。開いていたものが消えたら、残りの先頭のタスクを開く。
   */
  async syncRepos() {
    const latest = await this.projects.list();
    const fresh = latest.filter((r) => !this.repos.some((x) => x.name === r.name));
    this.repos = latest.map((r) => this.repos.find((x) => x.name === r.name) ?? r);
    this.repoWorkspaces = this.repoWorkspaces.filter((t) => this.repos.some((r) => r.name === t.repo.name));
    if (!this.byId(this.activeId ?? '')) this.activeId = this.openTasks[0]?.id ?? null;
    await Promise.all(fresh.map((r) => this.refreshGit(r)));
  }

  /** プロジェクトを一覧から外す（そのタスクも一覧から消える）。開いていたものが消えたら、残りの先頭のタスクを開く。 */
  async removeRepo(repo: RepoRef) {
    await this.projects.remove(repo);
    this.repos = this.repos.filter((r) => r.name !== repo.name);
    this.repoWorkspaces = this.repoWorkspaces.filter((t) => t.repo.name !== repo.name);
    if (!this.byId(this.activeId ?? '')) this.activeId = this.openTasks[0]?.id ?? null;
  }

  tasksOf(repo: string): Task[] {
    return this.list.filter((t) => t.repo.name === repo);
  }

  focus(id: string) {
    if (this.byId(id)) this.activeId = id;
  }

  /**
   * プロジェクトそのもの（ワークツリーを作らずリポジトリのフォルダ）を作業場所として開く。
   * 初めて開いたときに作業場所を作り、true を返す（呼び出し側がセッションを始める）。
   */
  focusRepo(repo: RepoRef, agent: string): { workspace: Task; created: boolean } {
    const id = repoWorkspaceId(repo);
    const existing = this.repoWorkspaces.find((t) => t.id === id);
    this.activeId = id;
    if (existing) return { workspace: existing, created: false };
    this.repoWorkspaces.push({ id, repo, slug: '@repo', title: repo.name, agent, kind: 'repo' });
    return { workspace: this.repoWorkspaces.at(-1)!, created: true };
  }

  isDone(id: string) {
    return this.doneIds.includes(id);
  }

  /** 対応済みにする・取り消す（core のコマンド）。片付けそのものは呼び出し側が先に済ませる。 */
  async setDone(id: string, done: boolean, cleanup: Cleanup = 'none') {
    await this.core.run(done ? 'task.markDone' : 'task.reopen', done ? { task: id, cleanup } : { task: id });
  }

  /** ドラッグでの並び替え。⌘1〜⌘9 の番号もこの順に付く。 */
  async moveTask(fromId: string, toId: string) {
    await this.core.run('task.move', { task: fromId, to: toId });
  }

  /**
   * プロジェクトにタスクを足して開く。slug は指定（Issue なら issue-N）か、タスク名の英数字から作る。
   * 重なりの解消は core が行い、返ってきた ID を使う。
   */
  // shortcut: 一覧に足すだけ。worktree を作る処理ができたら（P3）そのコマンドを通す
  async add(
    repo: Task['repo'],
    title: string,
    agent: string,
    launch?: TaskLaunch,
    preferredSlug?: string,
    issues?: Task['issues'],
    /** 作ったタスクを開く（定期実行のように裏で作るときは false。作業中の画面を切り替えない） */
    focus = true,
  ): Promise<Task> {
    const slug = preferredSlug || slugify(title) || undefined;
    // 付帯情報も core に保存し（再起動しても残る）、一覧は core から戻った値で組み立てる
    const meta: TaskMeta = JSON.parse(JSON.stringify({ agent, launch, issues }));
    const s = (await this.core.run('task.add', { project: repo.name, title, meta, ...(slug ? { slug } : {}) })) as TaskSummary;
    // できたタスクは返す（ここで投げると、呼ぶ側が「作れなかった」として作ったワークツリーを消すため）。一覧は次の知らせで読み直す
    await this.refresh().catch((e) => console.error('タスクの一覧を読み直せない', e));
    if (focus) this.activeId = s.id;
    return this.byId(s.id) ?? { id: s.id, repo, slug: s.id.slice(repo.name.length + 1), title, agent, launch, issues };
  }

  /** タスクの起動の条件を書き換える（ブランチとワークツリーをあとで作ったとき） */
  async setLaunch(id: string, launch: TaskLaunch) {
    await this.core.run('task.setMeta', { task: id, key: 'launch', value: JSON.parse(JSON.stringify(launch)) });
    await this.refresh();
  }

  byId(id: string): Task | undefined {
    return this.list.find((t) => t.id === id) ?? this.repoWorkspaces.find((t) => t.id === id);
  }
}

const summaryOf = (t: Task): TaskSummary => ({ id: t.id, project: t.repo.name, title: t.title });
