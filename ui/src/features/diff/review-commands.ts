import type { AppContext } from '../../app/context';
import { objectArgs } from '../../domain/command.ts';
import { bracketed } from '../../domain/bracketed-paste.ts';
import { formatNotes } from '../../domain/review-notes.ts';

/** 送り先を探すターミナルの一覧の形（core の terminal.list） */
interface TerminalRow {
  id: string;
  task: string;
  foreground: string | null;
  agent?: { state: string } | null;
}


/**
 * 差分のメモのコマンド。`review.sendNotes` はメモをまとめて、そのタスクのエージェントに送る:
 * ターミナルでエージェント（claude・codex）が動いていればそこに貼り付けて送り、無ければチャット、どちらも無ければクリップボードに写す。
 * 送ったら（クリップボードのときは残す）メモを消す。戻り値でまとめて外す。
 */
export function registerReviewCommands(app: AppContext): () => void {
  const { commands, tasks, reviewNotes, ports, sessions, ui } = app;
  const off = commands.register({
    id: 'review.sendNotes',
    title: '差分のメモをエージェントに送る',
    args: objectArgs({ task: { type: 'string', description: 'タスクの ID。省略すると今開いているタスク' } }),
    when: 'activeTask',
    run: async (a) => {
      const taskId = typeof a.task === 'string' ? a.task : tasks.activeId;
      const notes = taskId ? reviewNotes.list(taskId) : [];
      if (!taskId || !notes.length) return;
      const text = formatNotes(notes);
      const terminals = (await ports.core.run('terminal.list', {})) as TerminalRow[];
      const agent = terminals.find((t) => t.task === taskId && (t.agent || ['claude', 'codex'].includes(t.foreground ?? '')));
      if (agent?.agent?.state === 'waiting') {
        // 承認を待っている画面に貼り付けと Enter を送ると、選んでいる答え（許可など）で答えてしまう
        ui.notice = 'ターミナルのエージェントが承認を待っているので送りませんでした（メモは残しています）';
        return;
      }
      if (agent) {
        await ports.core.run('terminal.write', { id: agent.id, data: bracketed(text) });
        // 貼り付けを受け取ってから送る（同じ書き込みに Enter を含めると、貼り付けの途中として扱うエージェントがある）
        await new Promise((r) => setTimeout(r, 150));
        await ports.core.run('terminal.write', { id: agent.id, data: '\r' });
        ui.notice = `メモ ${notes.length} 件を、ターミナルのエージェントに送りました`;
      } else if (sessions.get(taskId)) {
        // 送れなかったら、メモは消さずに残す
        if (!(await sessions.send(taskId, text))) {
          ui.notice = 'チャットのエージェントに送れませんでした（メモは残しています）';
          return;
        }
        ui.notice = `メモ ${notes.length} 件を、チャットのエージェントに送りました`;
      } else {
        await navigator.clipboard.writeText(text);
        ui.notice = 'このタスクで動いているエージェントが無いので、メモをクリップボードに写しました';
        return;
      }
      await reviewNotes.set(taskId, []);
    },
  });
  return off;
}
