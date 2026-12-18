import type { AgentEmission } from '../../domain/session-event';
import type { Task } from '../../domain/task';
import type { AgentPort, AgentSession } from '../../ports/AgentPort';
import { SCRIPTS, type Step } from './scripts';

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const jitter = (min: number, max: number) => min + Math.random() * (max - min);

/** 台本どおりに ACP のイベントを流す偽エージェント。文字はトークン程度の粒度で流す。 */
export class FakeAgentAdapter implements AgentPort {
  start(task: Task, emit: (e: AgentEmission) => void, opts: { resume?: boolean } = {}): AgentSession {
    let stopped = false;
    let seq = 0;
    const waiting = new Map<string, (allow: boolean) => void>();
    let queue = Promise.resolve();

    const stream = async (type: 'message_chunk' | 'thought_chunk', text: string) => {
      const chars = [...text];
      for (let i = 0; i < chars.length && !stopped; ) {
        const n = Math.ceil(jitter(2, 6));
        emit({ type, text: chars.slice(i, i + n).join('') });
        i += n;
        await sleep(jitter(15, 40));
      }
    };

    const run = async (steps: Step[]) => {
      for (const step of steps) {
        if (stopped) return;
        await sleep(jitter(150, 500));
        if ('say' in step) await stream('message_chunk', step.say);
        else if ('think' in step) await stream('thought_chunk', step.think);
        else if ('error' in step) return emit({ type: 'error', text: step.error });
        else if ('loop' in step) {
          while (!stopped) {
            await stream('message_chunk', `\n\n第 ${++seq} 段落。` + 'ストリームの描画テストを続けています。'.repeat(6));
            const toolId = `t${seq}`;
            emit({ type: 'tool_start', toolId, kind: 'read', title: `src/module-${seq}.ts` });
            await sleep(300);
            emit({ type: 'tool_end', toolId, ok: true });
          }
        } else if ('tool' in step) {
          const toolId = `t${++seq}`;
          emit({ type: 'tool_start', toolId, ...step.tool });
          await sleep(jitter(300, 900));
          emit({ type: 'tool_end', toolId, ok: !step.fail });
        } else if ('ask' in step) {
          const requestId = `p${++seq}`;
          const allowed = await new Promise<boolean>((resolve) => {
            waiting.set(requestId, resolve);
            emit({ type: 'permission', requestId, request: { agent: task.agent, ...step.ask } });
          });
          if (!allowed) await stream('message_chunk', step.onDenied ?? '拒否されたので、この操作は行いません。');
        }
      }
      if (!stopped) emit({ type: 'turn_end' });
    };

    // 続きとして始めるときは、台本（最初の指示への返事）を流し直さない
    const script = SCRIPTS[task.slug] ?? [{ say: '（このタスクの台本はありません）' }];
    // 台本が空なら（サイドチャット）、送られるまで何もしない
    if (!opts.resume && script.length) queue = queue.then(() => run(script));

    return {
      send(text: string) {
        queue = queue.then(() => run([{ think: `「${text}」への返事を考える。` }, { say: `（モック）「${text}」を受け取りました。` }]));
      },
      respond(requestId: string, allow: boolean) {
        waiting.get(requestId)?.(allow);
        waiting.delete(requestId);
      },
      stop() {
        stopped = true;
      },
    };
  }
}
