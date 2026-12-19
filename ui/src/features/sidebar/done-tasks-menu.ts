import type { MenuAction } from '../../components/Menu.svelte';

/**
 * プロジェクトの ⋯ の「対応済み (件数)」の行。カーソルを乗せると、対応済みのタスクが新しい順に横に開く。
 * `done` は一覧の順（core が対応済みにしたタスクを末尾へ移すので、古い順）。0 件なら押せない形で出す。
 * 各行は押すとそのタスクを開き、右端のアイコンで未対応に戻す（戻したらメニューを作り直す）。開いているタスクの行には印を付ける。
 */
export function doneTasksMenu(
  done: { id: string; title: string }[],
  open: (id: string) => void,
  reopen: (id: string) => Promise<unknown>,
  /** 今開いているタスク。その行に印を付ける */
  activeId: string | null = null,
): MenuAction {
  return {
    label: `対応済み (${done.length})`,
    icon: 'check',
    disabled: !done.length,
    submenu: done.length
      ? done.toReversed().map((t) => ({
          label: t.title,
          checked: t.id === activeId,
          run: () => open(t.id),
          trailing: { label: '未対応に戻す', icon: 'undo', always: true, run: (refresh: () => void) => void reopen(t.id).then(refresh) },
        }))
      : undefined,
  };
}
