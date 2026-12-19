/** 設定の左列の分類を、まとまりごとに並べる。見出しをクリックすると開閉する。 */
export const CATEGORY_GROUPS: { title: string; categories: string[] }[] = [
  { title: 'プロジェクト', categories: ['project'] },
  { title: '見た目', categories: ['appearance', 'layout', 'keybindings'] },
  { title: 'エージェント', categories: ['agents', 'mcp', 'approval', 'hooks', 'schedules'] },
  { title: '作業場所', categories: ['worktree', 'terminal', 'diff', 'editor', 'scm'] },
  { title: '連携', categories: ['github'] },
  { title: 'その他', categories: ['notifications', 'timeline'] },
];

/** 設定ファイルに値を持たず、画面だけで出す分類（名前 → 説明）。github: GitHub CLI（gh）の入れ方とログイン */
export const UI_CATEGORIES: Record<string, string> = { github: 'GitHub（gh CLI の接続）' };
