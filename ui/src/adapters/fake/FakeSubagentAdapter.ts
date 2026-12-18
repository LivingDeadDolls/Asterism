import type { Subagent } from '../../domain/subagent';
import type { Task } from '../../domain/task';
import type { SubagentPort } from '../../ports/SubagentPort';

const BY_SLUG: Record<string, Subagent[]> = {
  'fix-login': [
    { id: 's1', name: 'explorer', status: 'done', task: 'リダイレクト先を決めている箇所を探す', lastMessage: 'src/auth/callback.ts の 14 行目' },
    { id: 's2', name: 'test-runner', status: 'running', task: '認証まわりのテストを流す', lastMessage: '12 / 30 件 通過' },
  ],
  'refactor-api': [
    { id: 's3', name: 'reviewer', status: 'done', task: '重複している fetch を洗い出す', lastMessage: '6 か所見つかりました' },
  ],
  'bump-deps': [{ id: 's4', name: 'installer', status: 'failed', task: '依存を入れ直す', lastMessage: 'rm -rf が拒否されました' }],
};

export class FakeSubagentAdapter implements SubagentPort {
  async list(task: Task): Promise<Subagent[]> {
    return BY_SLUG[task.slug] ?? [];
  }

  watch(): () => void {
    return () => {};
  }

  async transcript(): Promise<string | null> {
    return null;
  }
}
