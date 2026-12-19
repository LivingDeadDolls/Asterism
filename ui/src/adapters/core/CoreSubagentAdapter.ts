import type { Subagent } from '../../domain/subagent';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { SubagentPort } from '../../ports/SubagentPort';

/** Rust の asterism-terminal の `Subagent`（terminal.list の各行の subagents） */
interface Wire {
  id: string;
  kind: string;
  description: string;
  status: Subagent['status'];
  started: number;
  ended?: number;
  lastMessage?: string;
  transcript?: string;
}

/**
 * そのタスクのターミナルで動くエージェントのサブエージェント（core が Claude Code のフックで覚えたもの）。
 * サブエージェントの知らせが無いエージェント（Codex など）は空。
 */
export class CoreSubagentAdapter implements SubagentPort {
  private core: CorePort;
  private listen: (on: (task: string) => void) => () => void;

  constructor(core: CorePort, listen: (on: (task: string) => void) => () => void) {
    this.core = core;
    this.listen = listen;
  }

  async list(task: Task): Promise<Subagent[]> {
    const terminals = (await this.core.run('terminal.list', {})) as { task: string; subagents?: Wire[] }[];
    return terminals
      .filter((t) => t.task === task.id)
      .flatMap((t) => t.subagents ?? [])
      .map((s) => ({
        id: s.id,
        name: s.kind,
        status: s.status,
        task: s.description,
        lastMessage: s.lastMessage ?? '',
        started: s.started,
        ended: s.ended,
        transcript: s.transcript,
      }));
  }

  watch(task: Task, on: () => void): () => void {
    return this.listen((t) => {
      if (t === task.id) on();
    });
  }

  async transcript(agent: Subagent): Promise<string | null> {
    if (!agent.transcript) return null;
    return ((await this.core.run('agentHistory.subagentTranscript', { path: agent.transcript })) as string | null) ?? null;
  }
}
