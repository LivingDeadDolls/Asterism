/** 設定の左列の分類を、まとまりごとに並べる。見出しをクリックすると開閉する。 */
export const CATEGORY_GROUPS: { title: string; categories: string[] }[] = [
  { title: 'プロジェクト', categories: ['project'] },
  { title: '見た目', categories: ['appearance', 'layout', 'keybindings'] },
  { title: 'エージェント', categories: ['agents', 'mcp', 'approval', 'hooks', 'schedules'] },
  { title: '作業場所', categories: ['worktree', 'terminal', 'diff'] },
  { title: 'その他', categories: ['notifications', 'timeline'] },
];
