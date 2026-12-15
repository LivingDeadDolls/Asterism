import type { Issue } from '../../domain/issue';
import type { RepoRef } from '../../domain/task';
import type { IssuePort } from '../../ports/IssuePort';

const ISSUES: Record<string, Issue[]> = {
  'web-app': [
    { number: 142, title: 'ログイン後に元のページへ戻らない', labels: ['bug'], author: 'alice' },
    { number: 138, title: '一覧を CSV でダウンロードしたい', labels: ['enhancement'], author: 'bob' },
    { number: 131, title: 'API クライアントのエラー処理を共通化する', labels: ['refactor'], author: 'carol' },
    { number: 127, title: 'ダークモードで入力欄の文字が見えにくい', labels: ['bug', 'ui'], author: 'dave' },
  ],
  'cli-tool': [
    { number: 58, title: '--json オプションで結果を JSON で出したい', labels: ['enhancement'], author: 'erin' },
    { number: 54, title: 'Windows でパスの区切りが壊れる', labels: ['bug'], author: 'frank' },
  ],
};

/** モック用の固定の Issue。 */
export class FakeIssueAdapter implements IssuePort {
  async list(repo: RepoRef): Promise<Issue[]> {
    return ISSUES[repo.name] ?? [];
  }
}
