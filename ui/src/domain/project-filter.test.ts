import assert from 'node:assert/strict';
import { test } from 'node:test';
import { filterProjects } from './project-filter.ts';

const web = { name: 'web-app' };
const cli = { name: 'cli-tool' };
const empty = { name: 'docs' };
const t = (repo: { name: string }, slug: string, title: string) => ({ id: `${repo.name}/${slug}`, repo, slug, title, agent: 'claude' });
const tasks = [t(web, 'fix-login', 'ログインを直す'), t(web, 'add-export', 'CSV を出す'), t(cli, 'bump-deps', '依存を上げる')];

test('検索語がなければ全部（タスクのないプロジェクトも）', () => {
  assert.deepEqual(filterProjects([web, cli, empty], tasks, '').map((g) => [g.repo.name, g.tasks.length]), [['web-app', 2], ['cli-tool', 1], ['docs', 0]]);
});

test('プロジェクト名に一致すればタスクは全部、タスク名だけならそのタスクだけ', () => {
  assert.deepEqual(filterProjects([web, cli, empty], tasks, 'WEB').map((g) => [g.repo.name, g.tasks.length]), [['web-app', 2]]);
  assert.deepEqual(filterProjects([web, cli, empty], tasks, 'ログイン').map((g) => [g.repo.name, g.tasks.map((x) => x.slug)]), [['web-app', ['fix-login']]]);
  assert.deepEqual(filterProjects([web, cli, empty], tasks, 'bump').map((g) => g.repo.name), ['cli-tool']);
  assert.deepEqual(filterProjects([web, cli, empty], tasks, 'zzz'), []);
});
