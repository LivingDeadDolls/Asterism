import type { MenuAction } from '../components/Menu.svelte';
import { iconName } from '../components/icons/Icon.svelte';
import type { CommandArgs } from '../domain/command';
import type { MenuEntry } from '../domain/config/types.gen';
import { menuRows, type MenuRow } from '../domain/menu';
import type { WhenContext } from '../domain/when';
import type { CommandRegistry } from './commands';

const toItem =
  (commands: CommandRegistry) =>
  (row: MenuRow): 'separator' | MenuAction =>
    row === 'separator'
      ? row
      : {
          label: row.label,
          icon: iconName(row.icon),
          detail: row.detail,
          disabled: row.disabled,
          ...(row.submenu ? { submenu: row.submenu.map(toItem(commands)), inline: true } : { run: () => commands.run(row.id, row.args) }),
        };

/**
 * 設定のメニュー（`layout.menus.*`）を、メニューの部品に渡す形にする。開くたびに呼ぶ（when や選べる値が変わるため）。
 * `expand` の行は横に開かず、名前を見出しにして値ごとの行をその下に並べる（VS Code のターミナルの ⌄ と同じ形）。
 */
export function configMenu(commands: CommandRegistry, entries: MenuEntry[], ctx: WhenContext, fill: CommandArgs = {}): ('separator' | MenuAction)[] {
  return menuRows(entries, (id) => commands.get(id), ctx, fill).map(toItem(commands));
}
