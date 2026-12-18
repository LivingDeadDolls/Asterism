import type { Subagent } from '../domain/subagent';
import type { Task } from '../domain/task';

export interface SubagentPort {
  list(task: Task): Promise<Subagent[]>;
  /** そのタスクのサブエージェントが変わったら on を呼ぶ。戻り値でやめる */
  watch(task: Task, on: () => void): () => void;
  /** 発言の記録の文字（長ければ終わりの方）。読めなければ null */
  transcript(agent: Subagent): Promise<string | null>;
}
