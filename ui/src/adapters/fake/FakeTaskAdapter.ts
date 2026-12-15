import type { Task } from '../../domain/task';
import type { RepoPort } from '../../ports/RepoPort';
import type { TaskPort } from '../../ports/TaskPort';

const TASKS: { repo: string; slug: string; title: string; agent: string }[] = [
  { repo: 'web-app', slug: 'fix-login', title: 'ログイン後のリダイレクトが壊れているので直して', agent: 'claude' },
  { repo: 'web-app', slug: 'add-export', title: '一覧画面に CSV エクスポートを付けて', agent: 'codex' },
  { repo: 'web-app', slug: 'refactor-api', title: 'API クライアントの重複を整理して', agent: 'claude' },
  { repo: 'cli-tool', slug: 'bump-deps', title: '依存パッケージを最新にして', agent: 'gemini' },
  { repo: 'cli-tool', slug: 'stream-test', title: '（描画テスト）長い出力を流し続ける', agent: 'claude' },
];

/** モック用の固定タスク。リポジトリのパスは RepoPort から取る。 */
export class FakeTaskAdapter implements TaskPort {
  constructor(private readonly repos: RepoPort) {}

  async list(): Promise<Task[]> {
    const repos = await this.repos.list();
    return TASKS.map((t) => ({
      id: `${t.repo}/${t.slug}`,
      repo: repos.find((r) => r.name === t.repo) ?? { name: t.repo },
      slug: t.slug,
      title: t.title,
      agent: t.agent,
    }));
  }
}
