import type { RepoRef } from '../../domain/task';
import type { ProjectPort } from '../../ports/ProjectPort';
import type { RepoPort } from '../../ports/RepoPort';

// shortcut: 追加・除外したプロジェクトは localStorage に置く。SQLite の adapter ができたら差し替える
const ADDED = 'asterism.projects';
const HIDDEN = 'asterism.projects.hidden';

/** 最初から入っているリポジトリ（デモ）に、利用者が追加したフォルダを足し、一覧から外したものを除いた一覧。 */
export class LocalStorageProjectAdapter implements ProjectPort {
  constructor(private readonly builtin: RepoPort) {}

  async list(): Promise<RepoRef[]> {
    const hidden = read<string[]>(HIDDEN, []);
    const base = (await this.builtin.list()).filter((r) => !hidden.includes(key(r)));
    const added = read<RepoRef[]>(ADDED, []).filter((a) => !base.some((b) => b.root === a.root));
    return [...base, ...added];
  }

  async add(root: string): Promise<RepoRef> {
    const all = await this.list();
    const existing = all.find((r) => r.root === root);
    if (existing) return existing;
    const repo: RepoRef = { name: uniqueName(baseName(root), all.map((r) => r.name)), root };
    write(ADDED, [...read<RepoRef[]>(ADDED, []), repo]);
    write(HIDDEN, read<string[]>(HIDDEN, []).filter((h) => h !== root));
    return repo;
  }

  async remove(repo: RepoRef): Promise<void> {
    const added = read<RepoRef[]>(ADDED, []);
    if (added.some((a) => key(a) === key(repo))) write(ADDED, added.filter((a) => key(a) !== key(repo)));
    else write(HIDDEN, [...read<string[]>(HIDDEN, []), key(repo)]); // 最初から入っているものは「隠す」で外す
  }
}

const key = (r: RepoRef) => r.root ?? r.name;
const baseName = (path: string) => path.replace(/\/+$/, '').split('/').pop() || path;

function read<T>(k: string, fallback: T): T {
  try {
    return (JSON.parse(localStorage.getItem(k) ?? 'null') as T) ?? fallback;
  } catch {
    return fallback;
  }
}
const write = (k: string, v: unknown) => localStorage.setItem(k, JSON.stringify(v));

/** 同じ名前のプロジェクトがあれば、-2, -3 … を付ける（タスクの ID に名前を使うため）。 */
function uniqueName(name: string, taken: string[]): string {
  if (!taken.includes(name)) return name;
  let n = 2;
  while (taken.includes(`${name}-${n}`)) n++;
  return `${name}-${n}`;
}
