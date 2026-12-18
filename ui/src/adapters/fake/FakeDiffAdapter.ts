import { isAddedFile, type ChangedFile, type FileDiff } from '../../domain/diff.ts';
import type { Task } from '../../domain/task';
import type { DiffPort } from '../../ports/DiffPort';
import { DIFFS_BY_SLUG } from './diffs.ts';

/** 固定の差分（見本のタスク）。 */
export class FakeDiffAdapter implements DiffPort {
  async files(task: Task): Promise<ChangedFile[]> {
    return (DIFFS_BY_SLUG[task.slug] ?? []).map((d) => ({ path: d.path, kind: isAddedFile(d) ? 'A' : 'M' }));
  }

  async file(task: Task, file: ChangedFile): Promise<FileDiff> {
    return (DIFFS_BY_SLUG[task.slug] ?? []).find((d) => d.path === file.path) ?? { path: file.path, hunks: [] };
  }
}
