import type { Issue } from './issue.ts';
import { slugify } from './slug.ts';
import type { Task } from './task.ts';

/** タスクに取り込む Issue（core の forge.issue）。 */
export interface ImportedIssue {
  number: number;
  title: string;
  body: string;
  /** open か closed */
  state: string;
  url: string;
  /** Issue のリポジトリ（owner/name） */
  repo: string;
  /** プロジェクトの git の origin のリポジトリ（GitHub でなければ null） */
  projectRepo: string | null;
}

/** ブランチ名・ワークツリー名のもと（例: issue-123-fix-login-redirect。タイトルが英字でなければ issue-123） */
export function issueSlug(issue: Pick<ImportedIssue, 'number' | 'title'>): string {
  // 長いタイトルは 40 文字までの単語の切れ目で切る
  const full = slugify(issue.title);
  const rest = full.length <= 40 ? full : full.slice(0, 41).replace(/-[^-]*$/, '');
  return rest ? `issue-${issue.number}-${rest}` : `issue-${issue.number}`;
}

/** 最初の指示: Issue の URL と本文 */
export function issuePrompt(issue: Pick<ImportedIssue, 'url' | 'body'>): string {
  return issue.body.trim() ? `${issue.url}\n\n${issue.body.trim()}` : issue.url;
}

/** タスクの付帯情報に残す形（同じ Issue から作ったタスクを見つけるのに URL も残す） */
export function issueMeta(issue: ImportedIssue): Issue {
  return { number: issue.number, title: issue.title, labels: [], author: '', url: issue.url };
}

/** そのプロジェクトで、同じ Issue から作ったタスク（URL を持たない古いタスクは、プロジェクトのリポジトリの Issue の番号で比べる） */
export function taskFromIssue(tasks: Task[], repoName: string, issue: ImportedIssue): Task | undefined {
  const sameRepo = issue.repo === issue.projectRepo;
  return tasks.find((t) => t.repo.name === repoName && t.issues?.some((i) => (i.url ? i.url === issue.url : sameRepo && i.number === issue.number)));
}
