import { ISSUES } from './FakeIssueAdapter';
import type { Task } from '../../domain/task';
import type { RepoPort } from '../../ports/RepoPort';
import type { TaskPort } from '../../ports/TaskPort';

const TASKS: { repo: string; slug: string; title: string; agent: string; issues?: number[] }[] = [
  { repo: 'web-app', slug: 'fix-login', title: 'ログイン後のリダイレクトが壊れているので直して', agent: 'claude', issues: [142] },
  { repo: 'web-app', slug: 'add-export', title: '一覧画面に CSV エクスポートを付けて', agent: 'codex', issues: [138, 131, 127] },
  { repo: 'web-app', slug: 'refactor-api', title: 'API クライアントの重複を整理して', agent: 'claude' },
  { repo: 'cli-tool', slug: 'bump-deps', title: '依存パッケージを最新にして', agent: 'gemini' },
  { repo: 'cli-tool', slug: 'stream-test', title: '（描画テスト）長い出力を流し続ける', agent: 'claude' },
];

/** モック用の固定タスク。リポジトリのパスは RepoPort から取る。 */
export class FakeTaskAdapter implements TaskPort {
  constructor(private readonly repos: RepoPort) {}

  async list(): Promise<Task[]> {
    const repos = await this.repos.list();
    // 見本のリポジトリがあるものだけ（アプリでは見本を出さないので空になる）
    return TASKS.filter((t) => repos.some((r) => r.name === t.repo)).map((t) => ({
      id: `${t.repo}/${t.slug}`,
      repo: repos.find((r) => r.name === t.repo)!,
      slug: t.slug,
      title: t.title,
      agent: t.agent,
      issues: t.issues?.map((n) => ISSUES[t.repo].find((i) => i.number === n)!),
    }));
  }
}
