import type { PanelKind } from './config/types.gen';

export const PANEL_TITLES: Record<PanelKind, string> = {
  chat: 'Chat',
  diff: 'Diff',
  terminal: 'Terminal',
  preview: 'Preview',
};

export interface PanelParams {
  kind: PanelKind;
  taskId: string;
  /** Terminal: terminal.profiles のキー */
  profile?: string;
  /** Terminal: 起動項目（layout.menus.launchers）から開いたときの、その id（タブにそのロゴと名前を出し、環境変数を足す） */
  launcher?: string;
  /** Terminal: 起動直後に実行するコマンド */
  command?: string;
  /** Terminal: そのコマンドで起動したエージェントのプロファイルのキー（TUI のフックの承認の判定を、起動の承認モードと同じ上書きで読むため） */
  agent?: string;
  /** Preview: 開いている URL（配置と一緒に保存する） */
  url?: string;
  /** dockview のパネルの ID（中身を描くときに渡す。保存はしない） */
  panelId?: string;
  /** Terminal: 前面のコマンドに追従させる前のタブ名（配置と一緒に保存し、何も動いていないときはこれに戻す） */
  baseTitle?: string;
  /** タブ名を中身から変える口（中身を描くときに渡す。保存はしない） */
  tab?: PanelTab;
}

/** パネルの中身からタブを操作する口。 */
export interface PanelTab {
  title(): string;
  setTitle(title: string): void;
  /** 引数を足して覚える（配置と一緒に保存される） */
  remember(params: Partial<PanelParams>): void;
  /** タブが見えるようになったら呼ぶ（切り替えて前に出たときなど）。戻り値で外す */
  onVisible(listener: () => void): () => void;
}

/** ターミナルのタブ名: 前面でコマンドが動いていれば設定 terminal.tab_title の `{command}` にその名前を入れ、無ければ元の名前。 */
export function terminalTitle(base: string, foreground: string | null, template: string, profile?: string): string {
  if (!foreground) return base;
  const vars: Record<string, string | undefined> = { command: foreground, profile };
  return template.replace(/\{(\w+)\}/g, (_, k: string) => vars[k] ?? '').trim() || base;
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
  return uniqueTitle(named || PANEL_TITLES[params.kind], taken);
}

/** ほかのタブと同じ名前なら「名前 2」「名前 3」と番号を付ける（開くときも、前面のコマンドに追従して付け直すときも） */
export function uniqueTitle(base: string, taken: string[]): string {
  if (!taken.includes(base)) return base;
  let n = 2;
  while (taken.includes(`${base} ${n}`)) n++;
  return `${base} ${n}`;
}
