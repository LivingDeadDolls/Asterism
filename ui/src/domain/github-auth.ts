/** GitHub CLI（gh）の様子（core の forge.authStatus）。トークンは含まない。 */
export interface GhAuthStatus {
  installed: boolean;
  path: string | null;
  version: string | null;
  accounts: GhAccount[];
}

export interface GhAccount {
  host: string;
  login: string;
  active: boolean;
  /** success か、失敗の様子（error・timeout など） */
  state: string;
  /** 権限の並び（例: `repo, read:org, workflow`） */
  scopes: string;
  gitProtocol: string;
  tokenSource: string;
}

/** PR・Issue・CI を読むのに要る権限 */
export const NEEDED_SCOPES = ['repo', 'read:org'];

/** 次にしてもらうこと: missing（gh を入れる）・login（ログインする）・relogin（ログインし直す）・ok */
export type GhStep = 'missing' | 'login' | 'relogin' | 'ok';

export function ghStep(s: GhAuthStatus): GhStep {
  if (!s.installed) return 'missing';
  const active = s.accounts.filter((a) => a.active);
  if (!active.length) return 'login';
  return active.every((a) => a.state === 'success' && missingScopes(a).length === 0) ? 'ok' : 'relogin';
}

/** そのアカウントに足りない権限（トークンの種類によっては scopes が空で、そのときは分からないので足りているとみなす） */
export function missingScopes(a: GhAccount): string[] {
  if (!a.scopes.trim()) return [];
  const have = a.scopes.split(',').map((x) => x.trim());
  return NEEDED_SCOPES.filter((n) => !have.includes(n));
}

/** ターミナルで流すコマンド。ブラウザでログインし、git も https で gh の認証を使う */
export const GH_COMMANDS = {
  install: 'brew install gh',
  login: 'gh auth login --hostname github.com --git-protocol https --web',
  refresh: `gh auth refresh --hostname github.com --scopes ${NEEDED_SCOPES.join(',')}`,
  logout: (host: string, login: string) => `gh auth logout --hostname ${host} --user ${login}`,
};

/** `gh version 2.107.0 (2026-12-10)` から番号だけを取り出す（読めなければそのまま） */
export function ghVersionNumber(version: string): string {
  return version.match(/\d+\.\d+\.\d+/)?.[0] ?? version;
}

/** gh がトークンを置いている場所の表示名（keyring は macOS ではキーチェーン） */
export function tokenSourceLabel(source: string): string {
  if (source === 'keyring') return 'キーチェーン';
  if (/^(GH|GITHUB)_(ENTERPRISE_)?TOKEN$/.test(source)) return `環境変数 ${source}`;
  return source || '不明';
}

/** gh で GitHub を読めない理由（読めるなら null）。タスク作成の取り込みのメニューに出す */
export function ghUnavailable(s: GhAuthStatus): string | null {
  if (!s.installed) return 'GitHub CLI（gh）がインストールされていません（設定 > 連携 > GitHub でインストールできます）';
  if (!s.accounts.some((a) => a.active && a.state === 'success')) return 'gh にログインしていません（設定 > 連携 > GitHub でログインできます）';
  return null;
}
