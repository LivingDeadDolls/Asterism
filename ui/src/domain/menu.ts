import type { CommandArgs, CommandInfo } from './command.ts';
import type { MenuEntry } from './config/types.gen';
import { argChoices } from './palette.ts';
import { evalWhen, type WhenContext } from './when.ts';

/** 設定のメニュー（`layout.menus.*`）を組み立てた 1 行。 */
export type MenuRow =
  | 'separator'
  | {
      label: string;
      icon?: string;
      /** 右端に薄く出す補足（例: 既定のシェルの「既定」） */
      detail?: string;
      id: string;
      args: CommandArgs;
      /** コマンドの when が成り立たない、または登録されていないコマンド */
      disabled: boolean;
      /** `expand` を指定した行: 引数の値ごとの行（メニューでは見出しの下に並べ、ツールバーでは押すと開く） */
      submenu?: MenuRow[];
    };

/**
 * 設定のメニューの行を作る。
 * - 行の `when` が成り立たない行は出さない（VS Code の menus の when と同じ）
 * - コマンドの when が成り立たない行と、登録されていないコマンドの行は押せない形で出す（書き間違いに気づけるように）
 * - `fill` の引数は、コマンドがその引数を持つときだけ埋める（行の args が優先）
 * - 区切り線は、先頭・末尾・続けて 2 本になるものを落とす
 */
export function menuRows(entries: MenuEntry[], find: (id: string) => CommandInfo | undefined, ctx: WhenContext, fill: CommandArgs = {}): MenuRow[] {
  const rows: MenuRow[] = [];
  for (const e of entries) {
    if (e.command === '-') {
      if (rows.length && rows.at(-1) !== 'separator') rows.push('separator');
      continue;
    }
    if (!evalWhen(e.when, ctx)) continue;
    const info = find(e.command);
    const props = info?.args?.properties ?? {};
    const filled = Object.fromEntries(Object.entries(fill).filter(([k]) => k in props));
    const args = { ...filled, ...((e.args as CommandArgs | undefined) ?? {}) };
    const disabled = !info || !evalWhen(info.when, ctx);
    const row = { label: e.label ?? info?.title ?? e.command, icon: e.icon ?? undefined, id: e.command, args, disabled };
    if (e.expand) {
      const choices = info ? (argChoices(info, e.expand) ?? []) : [];
      if (!choices.length) continue;
      rows.push({ ...row, submenu: choices.map((c) => ({ label: c.title, icon: row.icon, detail: c.detail, id: e.command, args: { ...args, [e.expand!]: c.value }, disabled })) });
    } else rows.push(row);
  }
  if (rows.at(-1) === 'separator') rows.pop();
  return rows;
}
