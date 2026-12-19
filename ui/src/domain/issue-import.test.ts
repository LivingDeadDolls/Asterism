import assert from 'node:assert/strict';
import { test } from 'node:test';
import { issueMeta, issuePrompt, issueSlug, taskFromIssue, type ImportedIssue } from './issue-import.ts';
import type { Task } from './task.ts';

const issue: ImportedIssue = { number: 123, title: 'Fix login redirect', body: ' 本文 ', state: 'open', url: 'https://github.com/octo/app/issues/123', repo: 'octo/app', projectRepo: 'octo/app' };
const task = (repo: string, issues: Task['issues']): Task => ({ id: `${repo}/t`, repo: { name: repo }, slug: 't', title: 't', agent: 'claude', issues });

test('issueSlug は番号とタイトルから作り、英字の無いタイトルは番号だけ', () => {
  assert.equal(issueSlug(issue), 'issue-123-fix-login-redirect');
  assert.equal(issueSlug({ number: 7, title: 'ログインできない' }), 'issue-7');
  assert.equal(issueSlug({ number: 1, title: 'Feature Request: Add Student Search Option' }), 'issue-1-feature-request-add-student-search', '単語の途中で切らない');
});

test('issuePrompt は URL と本文（本文が空なら URL だけ）', () => {
  assert.equal(issuePrompt(issue), 'https://github.com/octo/app/issues/123\n\n本文');
  assert.equal(issuePrompt({ ...issue, body: '' }), issue.url);
});

test('taskFromIssue は同じプロジェクトの同じ Issue のタスク（URL が無い古いものは番号で）', () => {
  assert.ok(taskFromIssue([task('web', [issueMeta(issue)])], 'web', issue));
  assert.equal(taskFromIssue([task('other', [issueMeta(issue)])], 'web', issue), undefined, '別のプロジェクト');
  assert.ok(taskFromIssue([task('web', [{ number: 123, title: '', labels: [], author: '' }])], 'web', issue));
  assert.equal(taskFromIssue([task('web', [{ number: 123, title: '', labels: [], author: '' }])], 'web', { ...issue, repo: 'else/repo' }), undefined, '別のリポジトリの同じ番号');
});
