import type { Subagent } from '../domain/subagent';
import type { Task } from '../domain/task';

export interface SubagentPort {
  list(task: Task): Promise<Subagent[]>;
}
