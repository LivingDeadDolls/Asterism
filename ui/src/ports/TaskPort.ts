import type { Task } from '../domain/task';

export interface TaskPort {
  list(): Promise<Task[]>;
}
