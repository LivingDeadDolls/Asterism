import type { Task } from '../domain/task';
import type { TaskInfo } from '../domain/task-info';

export interface TaskInfoPort {
  info(task: Task): Promise<TaskInfo>;
}
