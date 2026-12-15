import type { RepoRef } from '../../domain/task';
import type { ProjectPort } from '../../ports/ProjectPort';
import type { RepoPort } from '../../ports/RepoPort';

// shortcut: 追加したプロジェクトは localStorage に置く。SQLite の adapter ができたら差し替える
const KEY = 'asterism.projects';

/** 最初から入っているリポジトリ（デモ）に、利用者が追加したフォルダを足した一覧。 */
export class LocalStorageProjectAdapter implements ProjectPort {
  constructor(private readonly builtin: RepoPort) {}

  async list(): Promise<RepoRef[]> {
    const base = await this.builtin.list();
    const added = this.load().filter((a) => !base.some((b) => b.root === a.root));
    return [...base, ...added];
  }

  async add(root: string): Promise<RepoRef> {
    const existing = (await this.list()).find((r) => r.root === root);
    if (existing) return existing;
    const all = await this.list();
    const repo: RepoRef = { name: uniqueName(baseName(root), all.map((r) => r.name)), root };
    localStorage.setItem(KEY, JSON.stringify([...this.load(), repo]));
    return repo;
  }

  private load(): RepoRef[] {
    try {
      return JSON.parse(localStorage.getItem(KEY) ?? '[]') as RepoRef[];
    } catch {
      return [];
    }
  }
}

const baseName = (path: string) => path.replace(/\/+$/, '').split('/').pop() || path;

/** 同じ名前のプロジェクトがあれば、-2, -3 … を付ける（タスクの ID に名前を使うため）。 */
function uniqueName(name: string, taken: string[]): string {
  if (!taken.includes(name)) return name;
  let n = 2;
  while (taken.includes(`${name}-${n}`)) n++;
  return `${name}-${n}`;
}
