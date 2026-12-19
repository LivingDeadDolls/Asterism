import type { ConversationRow } from '../../domain/conversation-rows.ts';
import { configContextOf, type Task } from '../../domain/task.ts';
import type { ConversationMessage, ConversationPort, AgentLaunchSpec } from '../../ports/ConversationPort.ts';
import type { CorePort } from '../../ports/CorePort.ts';

/** このウィンドウの受け口を付ける関数（アプリでは src-tauri の agent_attach）。 */
export type AttachConversations = (onMessage: (m: ConversationMessage) => void) => Promise<() => void>;

/** 本物のエージェントとの会話（core の agent.* → asterism-adapter-acp）。アプリ（Tauri）で使う。 */
export class CoreConversationAdapter implements ConversationPort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly cwd: (task: Task) => Promise<string>;
  readonly attach: AttachConversations;

  /** `cwd` はターミナルと同じ規則（ワークツリーを持つタスクはそのワークツリー。無ければエラー） */
  constructor(core: CorePort, cwd: (task: Task) => Promise<string>, attach: AttachConversations) {
    this.core = core;
    this.cwd = cwd;
    this.attach = attach;
  }

  async events(session: string): Promise<ConversationRow[]> {
    return (await this.core.run('session.events', { session })) as ConversationRow[];
  }

  async pending(session: string): Promise<number[]> {
    const all = (await this.core.run('agent.pending', {})) as { id: number; session: string }[];
    return all.filter((p) => p.session === session).map((p) => p.id);
  }

  async start(task: Task, agent: AgentLaunchSpec): Promise<{ started: boolean }> {
    const ctx = configContextOf(task);
    const out = (await this.core.run('agent.start', {
      session: task.id,
      program: agent.program,
      args: agent.args,
      env: agent.env,
      mcpServers: agent.mcpServers,
      cwd: await this.cwd(task),
      // タスクを作るときに選んだもの（null はエージェントの既定）。エージェントの選択肢に無ければ、core が会話に理由を出す
      model: task.launch?.model ?? null,
      effort: task.launch?.effort ?? null,
      // 承認ルールの判定に渡す文脈（ADE が設定を読む）
      context: { repoRoot: ctx.repoRoot, repoName: ctx.repoName, task: ctx.task, agent: ctx.agent },
    })) as { started: boolean };
    return { started: out.started };
  }

  async send(session: string, text: string): Promise<void> {
    await this.core.run('agent.send', { session, text });
  }

  async stop(session: string): Promise<void> {
    const running = ((await this.core.run('agent.status', {})) as { session: string }[]).some((s) => s.session === session);
    if (running) await this.core.run('agent.stop', { session });
  }

  async cancel(session: string): Promise<void> {
    await this.core.run('agent.cancel', { session });
  }

  async answer(id: number, allow: boolean): Promise<void> {
    await this.core.run('agent.answer', { id, allow });
  }
}
