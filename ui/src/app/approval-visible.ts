import { insideView } from '../domain/approval.ts';

/** 要素の全体が画面に見えているか: ウィンドウと、はみ出しを切る祖先（Chat のスクロール領域・dockview のグループなど）の見える範囲に入っている。裏のタブは DOM から外れるか大きさが 0 */
export function onScreen(el: Element): boolean {
  const box = el.getBoundingClientRect();
  if (!insideView(box, { top: 0, left: 0, right: innerWidth, bottom: innerHeight })) return false;
  for (let p = el.parentElement; p; p = p.parentElement) if (getComputedStyle(p).overflow !== 'visible' && !insideView(box, p.getBoundingClientRect())) return false;
  return true;
}

/**
 * `root` の中で、そのタスクの ⌘⏎・⌘⌫ で答えるカード（いちばん古い承認待ち。ApprovalCard の `data-approval`）が見えていれば、その承認要求の ID。
 * 見えていなければ null（スクロールでさかのぼっている・Chat が裏のタブ・カードが無い）
 */
export function visibleApproval(root: ParentNode | null | undefined, taskId: string): string | null {
  for (const c of root?.querySelectorAll<HTMLElement>('[data-approval]') ?? []) if (c.dataset.approval === taskId && c.dataset.request && onScreen(c)) return c.dataset.request;
  return null;
}
