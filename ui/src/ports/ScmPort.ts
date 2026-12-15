import type { ScmStatus } from '../domain/scm';
import type { Task } from '../domain/task';

export interface ScmPort {
  status(task: Task): Promise<ScmStatus>;
}
