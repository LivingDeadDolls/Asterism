import type { FileDiff } from '../../domain/diff';
import type { Task } from '../../domain/task';
import type { DiffPort } from '../../ports/DiffPort';
import { DIFFS_BY_SLUG } from './diffs';

export class FakeDiffAdapter implements DiffPort {
  async diff(task: Task): Promise<FileDiff[]> {
    return DIFFS_BY_SLUG[task.slug] ?? [];
  }
}
