import type { RepoRef, Task } from './task';

export interface ProjectGroup {
  repo: RepoRef;
  tasks: Task[];
}

/**
 * サイドバーの検索。プロジェクト名に一致すればそのタスクを全部、
 * そうでなければタスク名（タイトル・slug）に一致したタスクだけを残す。何も残らないプロジェクトは出さない。
 */
export function filterProjects(repos: RepoRef[], tasks: Task[], query: string): ProjectGroup[] {
  const q = query.trim().toLowerCase();
  const groups = repos.map((repo) => ({ repo, tasks: tasks.filter((t) => t.repo.name === repo.name) }));
  if (!q) return groups;
  const hit = (s: string) => s.toLowerCase().includes(q);
  return groups
    .map((g) => (hit(g.repo.name) ? g : { ...g, tasks: g.tasks.filter((t) => hit(t.title) || hit(t.slug)) }))
    .filter((g) => hit(g.repo.name) || g.tasks.length > 0);
}
