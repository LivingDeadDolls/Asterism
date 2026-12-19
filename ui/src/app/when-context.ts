import { insideView } from '../domain/approval';
import { flattenConfig } from '../domain/flatten-config';
import type { WhenContext, WhenValue } from '../domain/when';
import type { AppContext } from './context';

/** 今フォーカスがどこにあるか（when 式の `focus`）。 */
function focusArea(el: Element | null): string {
  if (!el || el === document.body) return 'none';
  if (el.closest('.xterm')) return 'terminal';
  if (el.closest('dialog')) return 'dialog';
  if (el.closest('[data-focus-area]')) return (el.closest('[data-focus-area]') as HTMLElement).dataset.focusArea ?? 'other';
  return 'other';
}

/**
 * `root` の中に、そのタスクの承認待ちのカードが見えているか。Chat が裏のタブにあると、カードは DOM に無いか矩形が 0。
 * スクロールで外れたカードも見えていないとみなす（タイムラインのスクロール領域 `[data-chat-scroll]` の見える範囲で判定）
 */
function approvalCardIn(root: ParentNode | null | undefined, taskId: string): boolean {
  return (
    !!root &&
    [...root.querySelectorAll<HTMLElement>('[data-approval]')].some((c) => {
      const view = c.closest('[data-chat-scroll]');
      return c.dataset.approval === taskId && insideView(c.getBoundingClientRect(), (view ?? c).getBoundingClientRect());
    })
  );
}

let lastConfig: unknown = null;
let lastFlat: Record<string, WhenValue> = {};

/**
 * when 式の文脈を作る。キー:
 * - `focus`（terminal / dialog / sidebar / workspace / rightPanel / palette / other / none）、`terminalFocus`、`inputFocus`
 * - `activeTask`、`taskKind`（task / repo）、`taskDone`、`taskDeferred`（ブランチとワークツリーをまだ作っていない）、`taskStatus`（idle / running / waiting / done / error）、`agent`
 * - `approvalPending`、`approvalVisible`（そのタスクの承認待ちのカードが画面に見えている）、`approvalChatFocus`（フォーカスが、
 *   そのカードと同じ Chat パネルの中にある）、`approvalComposerFocus`（フォーカスが、そのカードと同じ Chat パネルの空の入力欄にある）、`taskWindow`（タスク専用の別ウィンドウ）、`settingsOpen`、`paletteOpen`、`dialogOpen`（開いているダイアログがある）
 * - `config.<設定のパス>`（例: `config.appearance.theme`）
 *
 * `taskId` を渡すと、タスクの項目はそのタスクのものになる（カードの右クリックメニューなど）。
 */
export function whenContext(app: Pick<AppContext, 'tasks' | 'sessions' | 'ui' | 'config'>, taskId?: string): WhenContext {
  const { tasks, sessions, ui, config } = app;
  const el = document.activeElement;
  const task = taskId ? tasks.list.find((t) => t.id === taskId) : tasks.active;
  const session = task ? sessions.get(task.id) : undefined;
  const snapshot = config.snapshot?.config;
  if (snapshot !== lastConfig) {
    lastConfig = snapshot;
    lastFlat = flattenConfig(snapshot ?? {});
  }
  return {
    ...lastFlat,
    focus: focusArea(el),
    terminalFocus: !!el?.closest('.xterm'),
    inputFocus: !!el && (el.matches('input, textarea, select, [contenteditable=""], [contenteditable="true"]') || !!el.closest('.xterm')),
    activeTask: !!task,
    taskKind: task ? (task.kind ?? 'task') : null,
    taskDone: !!task && tasks.isDone(task.id),
    taskDeferred: !!task?.launch?.deferred,
    taskStatus: session?.status ?? null,
    agent: task?.agent ?? null,
    approvalPending: !!session?.pending,
    approvalVisible: !!task && approvalCardIn(document, task.id),
    // body は数えない（WebKit ではボタンのクリックでフォーカスが乗らず body に落ちるため、サイドバーなどを押した後と見分けられない）
    approvalChatFocus: !!task && approvalCardIn(el?.closest('[data-chat]'), task.id),
    // 空かどうかは Composer の submit と同じ見方（空白だけなら送らない）
    approvalComposerFocus:
      !!task &&
      el instanceof HTMLTextAreaElement &&
      el.dataset.composer !== undefined &&
      !el.value.trim() &&
      approvalCardIn(el.closest('[data-chat]'), task.id),
    taskWindow: ui.taskWindow,
    settingsOpen: ui.settingsOpen,
    paletteOpen: ui.palette !== null,
    // フォーカスが body に戻っていても、モーダルの裏の画面は操作していない
    dialogOpen: !!document.querySelector('dialog[open]'),
  };
}
