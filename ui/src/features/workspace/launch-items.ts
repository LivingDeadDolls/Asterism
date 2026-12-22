import type { AppContext } from '../../app/context';
import type { IconName } from '../../components/icons/Icon.svelte';
import type { Launcher } from '../../domain/config/types.gen';
import { keyLabel } from '../../domain/keybinding';

/** 起動項目（設定 layout.menus.launchers。並びはこの順） */
export function launchers(app: Pick<AppContext, 'config'>): Launcher[] {
  return app.config.snapshot?.config.layout.menus.launchers ?? [];
}

/** 起動項目の線画アイコン（command の項目にロゴが無いときはターミナル） */
export function launcherIcon(l: Pick<Launcher, 'kind'>): IconName {
  return l.kind === 'diff' ? 'diff' : 'terminal';
}

/** その起動項目に割り当てたキー（引数なしの割り当てのうち最初のもの）。無ければ null */
export function launchKey(app: Pick<AppContext, 'config'>, id: string): string | null {
  const b = app.config.snapshot?.config.keybindings.bindings.find((k) => k.command === `launch.${id}` && !k.args);
  return b ? keyLabel(b.key) : null;
}
