import { moveItem } from '../../domain/reorder';
import { slugify, uniqueSlug } from '../../domain/slug';
import { repoWorkspaceId, type RepoRef, type Task, type TaskLaunch } from '../../domain/task';
import type { ProjectPort } from '../../ports/ProjectPort';
import type { RepoGitPort } from '../../ports/RepoGitPort';
import type { TaskPort } from '../../ports/TaskPort';

/**
 * プロジェクト（リポジトリ）とタスクの一覧。タスクのないプロジェクトも並べる。
 * プロジェクトそのものを作業場所として開いたときは、タスクと同じ形（kind: 'repo'）で repoWorkspaces に持つ。
 */
export class TaskStore {
  repos = $state<RepoRef[]>([]);
  /** サイドバーのタスク行に並ぶタスク */
  list = $state<Task[]>([]);
  /** プロジェクトそのものの作業場所（開いたものだけ） */
  repoWorkspaces = $state<Task[]>([]);
  activeId = $state<string | null>(null);
  active = $derived(this.byId(this.activeId ?? ''));
  /** この PC で git が使えるか（git init を勧めてよいか）。 */
  gitAvailable = $state(false);

  constructor(
    private readonly port: TaskPort,
    private readonly projects: ProjectPort,
    private readonly git: RepoGitPort,
  ) {}

  async init() {
    [this.repos, this.list] = await Promise.all([this.projects.list(), this.port.list()]);
    this.activeId ??= this.list[0]?.id ?? null;
    // git かどうかとブランチ名は毎回フォルダを見て決める（あとから git init・ブランチの切り替えがあるため）
    await Promise.all([...this.repos.map((r) => this.refreshGit(r)), this.git.available().then((ok) => (this.gitAvailable = ok))]);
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

  /** プロジェクトを一覧から外す（そのタスクも一覧から消える）。開いていたものが消えたら、残りの先頭のタスクを開く。 */
  async removeRepo(repo: RepoRef) {
    await this.projects.remove(repo);
    this.repos = this.repos.filter((r) => r.name !== repo.name);
    this.list = this.list.filter((t) => t.repo.name !== repo.name);
    this.repoWorkspaces = this.repoWorkspaces.filter((t) => t.repo.name !== repo.name);
    if (!this.byId(this.activeId ?? '')) this.activeId = this.list[0]?.id ?? null;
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

  /** 1 始まりの番号でタスクを開く（`task.focus.N`）。 */
  focusNth(n: number) {
    const t = this.openTasks[n - 1];
    if (t) this.activeId = t.id;
  }

  /** 対応済みにしたタスクの ID（サイドバーの「対応済み」の中に移す）。 */
  // shortcut: 保存しない。SQLite の adapter ができたらタスクと一緒に保存する
  doneIds = $state<string[]>([]);
  /** 対応済みではないタスク（⌘1〜⌘9 の番号はこの順に付く） */
  openTasks = $derived(this.list.filter((t) => !this.doneIds.includes(t.id)));

  isDone(id: string) {
    return this.doneIds.includes(id);
  }

  setDone(id: string, done: boolean) {
    this.doneIds = done ? [...new Set([...this.doneIds, id])] : this.doneIds.filter((d) => d !== id);
  }

  /** ドラッグでの並び替え（同じプロジェクトの中）。⌘1〜⌘9 の番号もこの順に付く。 */
  moveTask(fromId: string, toId: string) {
    const order = moveItem(this.list.map((t) => t.id), fromId, toId);
    this.list = order.map((id) => this.list.find((t) => t.id === id)!);
  }

  /** プロジェクトにタスクを足して開く。slug は指定（Issue なら issue-N）か、タスク名の英数字から作る。 */
  // shortcut: 一覧に足すだけ。worktree を作る処理ができたら TaskPort 経由にする
  add(repo: Task['repo'], title: string, agent: string, launch?: TaskLaunch, preferredSlug?: string, issues?: Task['issues']): Task {
    const taken = this.list.filter((t) => t.repo.name === repo.name).map((t) => t.slug);
    const slug = uniqueSlug(preferredSlug || slugify(title) || 'task', taken);
    const task: Task = { id: `${repo.name}/${slug}`, repo, slug, title, agent, launch, issues };
    this.list.push(task);
    this.activeId = task.id;
    return task;
  }

  byId(id: string): Task | undefined {
    return this.list.find((t) => t.id === id) ?? this.repoWorkspaces.find((t) => t.id === id);
  }
}
