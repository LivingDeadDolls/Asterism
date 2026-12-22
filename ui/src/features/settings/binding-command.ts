import type { CommandArgs, CommandInfo } from '../../domain/command.ts';
import { argChoices } from '../../domain/palette.ts';

/** command を `-` にした割り当て（そのキーの割り当てを解除する）の名前 */
export const UNBIND_TITLE = '割り当てを解除';

/**
 * キー割り当ての行に出すコマンドの名前。引数が 1 つで選べる値の名前が分かれば、パレットと同じく「名前: 値の名前」にする。
 * 登録されていないコマンドは ID のまま
 */
export function bindingTitle(id: string, args: CommandArgs | undefined, get: (id: string) => CommandInfo | undefined): string {
  if (id === '-') return UNBIND_TITLE;
  const info = get(id);
  if (!info) return id;
  const keys = Object.keys(args ?? {});
  if (keys.length !== 1) return info.title;
  const value = args![keys[0]];
  const choice = argChoices(info, keys[0])?.find((o) => JSON.stringify(o.value) === JSON.stringify(value));
  return choice ? `${info.title}: ${choice.title}` : info.title;
}

/**
 * 「追加」で選べるコマンド。パレットに出るもの（hidden でない）を名前の順に並べる。
 * 「上書き」で写したコマンドは、hidden や未登録でも選べるように残す（select が空にならないように）
 */
export function bindingChoices(all: CommandInfo[], current: string): { id: string; title: string }[] {
  const list = all.filter((c) => !c.hidden || c.id === current).map((c) => ({ id: c.id, title: c.title }));
  if (current !== '-' && !list.some((c) => c.id === current)) list.push({ id: current, title: current });
  return list.sort((a, b) => a.title.localeCompare(b.title, 'ja'));
}
