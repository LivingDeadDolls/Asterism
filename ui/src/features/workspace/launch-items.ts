import type { AppContext } from '../../app/context';
import type { IconName } from '../../components/icons/Icon.svelte';
import { keyLabel } from '../../domain/keybinding';
import { programOf } from '../../domain/launch-row';

/** タブ列の ⌄ の一番上の列に並べられる項目（設定 layout.menus.tab_new_row の ID はコマンド ID）。 */
export interface LaunchItem {
  /** コマンド ID（terminal.new・panel.openDiff・user.<名前>） */
  id: string;
  label: string;
  /** 線画のアイコン（provider が無いとき） */
  icon: IconName;
  /** プロバイダーのロゴ（ユーザーコマンドの icon） */
  provider?: string;
  /** この PC で起動できる（ユーザーコマンドは、コマンド行の最初の語が PATH にある） */
  installed: boolean;
  /** ユーザーコマンドの名前（設定 terminal.commands のキー）。Terminal と Diff には無い */
  user?: string;
}

/** 並べられる項目の全部（既定の順: Terminal・Diff・ユーザーコマンドの名前順） */
export function launchItems(app: Pick<AppContext, 'config' | 'installed'>): LaunchItem[] {
  const defs = app.config.snapshot?.config.terminal.commands ?? {};
  const users = Object.entries(defs)
    .filter(([, d]) => d.command.trim())
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([name, d]): LaunchItem => ({
      id: `user.${name}`,
      label: d.title ?? name,
      icon: 'terminal',
      provider: d.icon ?? undefined,
      installed: app.installed.has(programOf(d.command)),
      user: name,
    }));
  return [
    { id: 'terminal.new', label: 'Terminal', icon: 'terminal', installed: true },
    { id: 'panel.openDiff', label: 'Diff', icon: 'diff', installed: true },
    ...users,
  ];
}

/** その項目に割り当てたキー（引数なしの割り当てのうち最初のもの）。無ければ null */
export function launchKey(app: Pick<AppContext, 'config'>, id: string): string | null {
  const b = app.config.snapshot?.config.keybindings.bindings.find((k) => k.command === id && !k.args);
  return b ? keyLabel(b.key) : null;
}
