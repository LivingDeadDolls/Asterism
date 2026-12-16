import type { LaunchRow } from './config/types.gen';

/**
 * タブ列の ⌄ の一番上に並べる起動の項目（設定 layout.menus.tab_new_row）。項目はコマンド ID。
 * Orca の「+」メニューの並び（order と hidden）と同じ形。
 */

/** 並べられる項目（all。既定の順）を、設定の並びにする。order に無いものは後ろに既定の順で続く */
export function arrangeRow(all: string[], row: LaunchRow | undefined): string[] {
  const order = (row?.order ?? []).filter((id, i, list) => all.includes(id) && list.indexOf(id) === i);
  return [...order, ...all.filter((id) => !order.includes(id))];
}

/** 列に出す項目（非表示にしたものを除く） */
export function visibleRow(all: string[], row: LaunchRow | undefined): string[] {
  return arrangeRow(all, row).filter((id) => !row?.hidden?.includes(id));
}

/** from を to の位置へ動かした並び。今は並べられない項目（CLI を外したなど）の位置は、後ろに残す */
export function reorderRow(all: string[], row: LaunchRow | undefined, from: string, to: string): string[] {
  const arranged = arrangeRow(all, row);
  const i = arranged.indexOf(from);
  const j = arranged.indexOf(to);
  if (i === -1 || j === -1 || i === j) return arranged;
  const next = arranged.filter((id) => id !== from);
  next.splice(next.indexOf(to) + (i < j ? 1 : 0), 0, from);
  return [...next, ...(row?.order ?? []).filter((id) => !all.includes(id))];
}

/** 表示と非表示を切り替えた hidden */
export function toggleHidden(row: LaunchRow | undefined, id: string): string[] {
  const hidden = row?.hidden ?? [];
  return hidden.includes(id) ? hidden.filter((h) => h !== id) : [...hidden, id];
}

/** コマンド行の最初の語（PATH にあるかを調べる名前） */
export function programOf(line: string): string {
  return line.trim().split(/\s+/)[0] ?? '';
}
