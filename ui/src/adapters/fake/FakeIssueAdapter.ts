import type { Issue } from '../../domain/issue';
import type { ImportedIssue } from '../../domain/issue-import';
import type { RepoRef } from '../../domain/task';
import type { IssuePort } from '../../ports/IssuePort';

export const ISSUES: Record<string, Issue[]> = {
  'web-app': [
    { number: 142, title: 'ログイン後に元のページへ戻らない', labels: ['bug'], author: 'alice', branches: ['fix/login-redirect'] },
    { number: 138, title: '一覧を CSV でダウンロードしたい', labels: ['enhancement'], author: 'bob', branches: ['feat/csv-export', 'feat/csv-export-v2'] },
    { number: 131, title: 'API クライアントのエラー処理を共通化する', labels: ['refactor'], author: 'carol' },
    { number: 127, title: 'ダークモードで入力欄の文字が見えにくい', labels: ['bug', 'ui'], author: 'dave' },
  ],
  'cli-tool': [
    { number: 58, title: '--json オプションで結果を JSON で出したい', labels: ['enhancement'], author: 'erin' },
    { number: 54, title: 'Windows でパスの区切りが壊れる', labels: ['bug'], author: 'frank' },
  ],
};

/** モック用の固定の Issue。番号（か URL の末尾の番号）で読む */
export class FakeIssueAdapter implements IssuePort {
  async get(repo: RepoRef, ref: string): Promise<ImportedIssue> {
    const number = Number(/(\d+)\/?$/.exec(ref.trim())?.[1]);
    const found = ISSUES[repo.name]?.find((i) => i.number === number);
    if (!found) throw new Error(`Issue ${ref} が見つかりません`);
    const url = `https://github.com/example/${repo.name}/issues/${number}`;
    return { number, title: found.title, body: '', state: 'open', url, repo: `example/${repo.name}`, projectRepo: `example/${repo.name}` };
  }
}
