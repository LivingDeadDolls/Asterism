import type { PanelKind } from './config/types.gen';

export const PANEL_TITLES: Record<PanelKind, string> = {
  chat: 'Chat',
  diff: 'Diff',
  terminal: 'Terminal',
};

export interface PanelParams {
  kind: PanelKind;
  taskId: string;
  /** Terminal: terminal.profiles のキー */
  profile?: string;
  /** Terminal: 起動直後に実行するコマンド */
  command?: string;
  /** dockview のパネルの ID（中身を描くときに渡す。保存はしない） */
  panelId?: string;
}

/**
 * 新しく開くタブの名前。Terminal は設定 terminal.tab_title のテンプレートで決める。
 * `{command}` は起動するコマンド名（claude など。無ければプロファイル名）、`{profile}` はプロファイル名。空になったら「Terminal」。
 * 同じ名前のタブがすでにあれば「名前 2」「名前 3」と番号を付ける。
 * shortcut: 開いたときの名前のまま。PTY ができたら、前面で動いているコマンド名に追従させる
 */
export function panelTitle(params: Pick<PanelParams, 'kind' | 'profile' | 'command'>, taken: string[], terminalTemplate = '{command}'): string {
  const command = params.command?.trim().split(/\s+/)[0].split('/').pop() || params.profile;
  const vars: Record<string, string | undefined> = { command, profile: params.profile };
  const named = params.kind === 'terminal' ? terminalTemplate.replace(/\{(\w+)\}/g, (_, k: string) => vars[k] ?? '').trim() : '';
  const base = named || PANEL_TITLES[params.kind];
  if (!taken.includes(base)) return base;
  let n = 2;
  while (taken.includes(`${base} ${n}`)) n++;
  return `${base} ${n}`;
}
