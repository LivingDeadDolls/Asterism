import type { AppContext } from '../../app/context';
import type { MenuItem } from '../../components/Menu.svelte';
import { objectArgs } from '../../domain/command.ts';
import { argChoices } from '../../domain/palette.ts';
import { formatNotes } from '../../domain/review-notes.ts';

/** 送り先の候補の 1 行（core の agent.targets）。reason があれば送れない */
interface AgentTarget {
  terminal: string;
  panel: string;
  agent: string;
  reason: string | null;
}

/** 本物のエージェントとのチャットを指す送り先（ほかはターミナルの ID） */
const CHAT = 'chat';

/** メニューを出す口。at は画面の座標（無ければ窓の中ほど） */
export type ShowMenu = (items: MenuItem[], at?: { x: number; y: number }) => void;

// 部品（.svelte）はブラウザで読み込むときだけ取り込む（node のテストは差し替える）
const showContextMenu: ShowMenu = (items, at) => void import('./send-menu.ts').then((m) => m.showMenu(items, at));

/**
 * 差分のメモのコマンド。`review.sendNotes` はメモをまとめて、そのタスクのエージェントに送る。
 * 送り先は送るたびにメニュー（メモの送り先）で選ぶ: そのタスクのエージェントのターミナル（core の agent.targets。送れないものは理由を添えて押せなくする）と、本物のエージェントとのチャット。
 * 送り先が 1 つでもメニューを出し、1 つも無ければクリップボードに写す（押せる送り先が無いときは、メニューにクリップボードを足す）。target を渡すと、メニューを出さずにそこへ送る。
 * 送るときに core（agent.prompt）とチャットがもう一度確かめ、断られたらメモを残して理由を出す。送ったらその分のメモを消す。戻り値でまとめて外す。
 */
export function registerReviewCommands(app: AppContext, showMenu: ShowMenu = showContextMenu): () => void {
  const { commands, tasks, reviewNotes, ports, sessions, ui } = app;

  async function sendTo(taskId: string, target: string) {
    // 押した時点のメモを送る（メニューを開いている間に足したものも含める）
    const notes = reviewNotes.list(taskId);
    if (!notes.length) return;
    const text = formatNotes(notes);
    if (target === CHAT) {
      // 偽のエージェント（launch の無いタスクのチャット）には送らない。送ったことになってメモが消えるため
      if (!sessions.isReal(taskId) || !(await sessions.send(taskId, text))) {
        ui.notice = 'チャットのエージェントに送信できませんでした（メモは残っています）';
        return;
      }
      ui.notice = `メモ ${notes.length} 件をチャットのエージェントに送信しました`;
    } else {
      // core が前面・承認待ちを確かめてから書く（終わってシェルに戻っていると、メモがコマンドとして実行される。承認の画面だと答えてしまう）
      try {
        await ports.core.run('agent.prompt', { terminal: target, text });
      } catch (e) {
        ui.notice = `ターミナルのエージェントに送信できませんでした（メモは残っています）: ${e instanceof Error ? e.message : String(e)}`;
        return;
      }
      ui.notice = `メモ ${notes.length} 件をターミナルのエージェントに送信しました`;
    }
    // 送った分だけ消す（送っている間にほかのウィンドウで足されたメモは残す）
    await reviewNotes.remove(taskId, notes.map((n) => n.id));
  }

  const off = commands.register({
    id: 'review.sendNotes',
    title: 'メモをエージェントに送信…',
    args: objectArgs({
      task: { type: 'string', description: 'タスクの ID（省略時は開いているタスク）' },
      target: { type: 'string', description: '送り先（ターミナルの ID か chat。省略時はメニューで選ぶ）' },
      at: { type: 'object', description: 'メニューを出す位置（画面の座標 x・y）' },
    }),
    when: 'activeTask',
    run: async (a) => {
      const taskId = typeof a.task === 'string' ? a.task : tasks.activeId;
      if (!taskId || !reviewNotes.list(taskId).length) return;
      if (typeof a.target === 'string') return sendTo(taskId, a.target);
      const terminals = (await ports.core.run('agent.targets', { task: taskId })) as AgentTarget[];
      const chat = sessions.isReal(taskId);
      const copy = async () => {
        await navigator.clipboard.writeText(formatNotes(reviewNotes.list(taskId)));
        ui.notice = 'メモをクリップボードにコピーしました';
      };
      if (!terminals.length && !chat) {
        await navigator.clipboard.writeText(formatNotes(reviewNotes.list(taskId)));
        ui.notice = 'このタスクで実行中のエージェントがないため、メモをクリップボードにコピーしました';
        return;
      }
      // 行はタブ名で、タブの並びに出す。dock にあるのは開いているタスクのタブだけ（パネルの ID はタスクをまたいで重なる）
      const focus = taskId === tasks.activeId ? commands.get('tab.focus') : undefined;
      const tabs = (focus && argChoices(focus, 'panel')) || [];
      const tabOf = (t: AgentTarget) => tabs.findIndex((p) => p.value === t.panel);
      const rows = terminals
        .map((t) => ({ ...t, tab: tabOf(t), name: tabs[tabOf(t)]?.title ?? t.agent }))
        .sort((a, b) => (a.tab < 0 ? tabs.length : a.tab) - (b.tab < 0 ? tabs.length : b.tab));
      const items: MenuItem[] = rows.map((t) => {
        // 同じ名前は、同じ名前の中の何番目かで見分ける。タブ名は前面のコマンドに追従して同じになるので、送り先でないタブも数える
        // （数えるのはタブの並び。グループをまたぐと作成順で、見た目の左右とは限らない）
        const same = t.tab >= 0 ? tabs.filter((p) => p.title === t.name).map((p) => p.value) : rows.filter((o) => o.name === t.name).map((o) => o.terminal);
        const n = same.indexOf(t.tab >= 0 ? t.panel : t.terminal) + 1;
        return {
          label: t.name,
          detail: same.length < 2 ? 'ターミナル' : t.tab >= 0 ? `同じ名前の ${n} つ目のタブ` : `ターミナル ${n}`,
          disabled: t.reason !== null,
          title: t.reason ?? undefined,
          run: () => void sendTo(taskId, t.terminal),
        };
      });
      if (chat) items.push({ label: 'チャット', run: () => void sendTo(taskId, CHAT) });
      // どれにも送れない（エージェントが終わった・承認待ちかを確認できない）ときも、メニューで行き止まりにしない
      if (!chat && terminals.every((t) => t.reason !== null)) items.push('separator', { label: 'クリップボードにコピー', run: () => void copy() });
      const at = a.at as { x?: unknown; y?: unknown } | undefined;
      showMenu([{ label: 'メモの送り先', inline: true, submenu: items }], typeof at?.x === 'number' && typeof at.y === 'number' ? { x: at.x, y: at.y } : undefined);
    },
  });
  return off;
}
