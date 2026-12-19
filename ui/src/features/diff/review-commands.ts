import type { AppContext } from '../../app/context';
import { objectArgs } from '../../domain/command.ts';
import { formatNotes } from '../../domain/review-notes.ts';

/** 送り先を探すターミナルの一覧の形（core の terminal.list） */
interface TerminalRow {
  id: string;
  task: string;
  foreground: string | null;
  exited?: boolean;
  agent?: { state: string } | null;
}

/**
 * 差分のメモのコマンド。`review.sendNotes` はメモをまとめて、そのタスクのエージェントに送る:
 * ターミナルでエージェント（claude・codex）が 1 つだけ動いていればそこに貼り付けて送り、無ければ本物のエージェントとのチャット、どちらも無ければクリップボードに写す。
 * ターミナルのエージェントが複数（ワークツリーを後から作ったときの調査のエージェントと実装のエージェントなど）なら、どれが実装の担当か分からないので送らない。
 * 送ったらその分のメモを消す（クリップボードのときは残す）。戻り値でまとめて外す。
 */
export function registerReviewCommands(app: AppContext): () => void {
  const { commands, tasks, reviewNotes, ports, sessions, ui } = app;
  const off = commands.register({
    id: 'review.sendNotes',
    title: 'メモをエージェントに送信',
    args: objectArgs({ task: { type: 'string', description: 'タスクの ID（省略時は開いているタスク）' } }),
    when: 'activeTask',
    run: async (a) => {
      const taskId = typeof a.task === 'string' ? a.task : tasks.activeId;
      const notes = taskId ? reviewNotes.list(taskId) : [];
      if (!taskId || !notes.length) return;
      const text = formatNotes(notes);
      const terminals = (await ports.core.run('terminal.list', {})) as TerminalRow[];
      const agents = terminals.filter((t) => t.task === taskId && !t.exited && (t.agent || ['claude', 'codex'].includes(t.foreground ?? '')));
      if (agents.length > 1) {
        ui.notice = `このタスクのターミナルでエージェントが ${agents.length} つ動いていて送り先を決められないため、送信しませんでした（メモは残っています）。使わないエージェント（調査のエージェントなど）を終了してから送信してください`;
        return;
      }
      const [agent] = agents;
      if (agent?.agent?.state === 'waiting') {
        // 承認を待っている画面に貼り付けと Enter を送ると、選んでいる答え（許可など）で答えてしまう
        ui.notice = 'ターミナルのエージェントが承認を待っているため、送信しませんでした（メモは残っています）';
        return;
      }
      if (agent) {
        // core が前面がエージェントかを確かめてから書く（終わってシェルに戻っていると、メモがコマンドとして実行される）
        try {
          await ports.core.run('agent.prompt', { terminal: agent.id, text });
        } catch (e) {
          ui.notice = `ターミナルのエージェントに送信できませんでした（メモは残っています）: ${e instanceof Error ? e.message : String(e)}`;
          return;
        }
        ui.notice = `メモ ${notes.length} 件をターミナルのエージェントに送信しました`;
      } else if (sessions.isReal(taskId)) {
        // 送れなかったら、メモは消さずに残す
        if (!(await sessions.send(taskId, text))) {
          ui.notice = 'チャットのエージェントに送信できませんでした（メモは残っています）';
          return;
        }
        ui.notice = `メモ ${notes.length} 件をチャットのエージェントに送信しました`;
      } else {
        // 偽のエージェント（launch の無いタスクのチャット）にも送らない。送ったことになってメモが消えるため
        await navigator.clipboard.writeText(text);
        ui.notice = 'このタスクで実行中のエージェントがないため、メモをクリップボードにコピーしました';
        return;
      }
      // 送った分だけ消す（送っている間にほかのウィンドウで足されたメモは残す）
      await reviewNotes.remove(taskId, notes.map((n) => n.id));
    },
  });
  return off;
}
