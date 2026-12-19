import type { IconName } from '../../components/icons/Icon.svelte';

/** 設定の左列の分類を、まとまりごとに並べる。見出しをクリックすると開閉する。 */
export const CATEGORY_GROUPS: { title: string; categories: string[] }[] = [
  { title: 'プロジェクト', categories: ['project'] },
  { title: '表示', categories: ['appearance', 'layout', 'keybindings'] },
  { title: 'エージェント', categories: ['agents', 'mcp', 'approval', 'hooks', 'schedules'] },
  { title: 'ワークスペース', categories: ['worktree', 'terminal', 'diff', 'editor', 'scm'] },
  { title: '連携', categories: ['github'] },
  { title: 'その他', categories: ['notifications', 'timeline'] },
];

/** 左列の分類の前に出すアイコン */
export const CATEGORY_ICONS: Record<string, IconName> = {
  project: 'folder',
  appearance: 'eye',
  layout: 'split-right',
  keybindings: 'keyboard',
  agents: 'bot',
  mcp: 'plug',
  approval: 'shield',
  hooks: 'link',
  schedules: 'clock',
  worktree: 'tree',
  terminal: 'terminal',
  diff: 'diff',
  editor: 'edit',
  scm: 'git',
  github: 'issue',
  notifications: 'bell',
  timeline: 'history',
};

/** 設定ファイルに値を持たず、画面だけで出す分類（キー → 名前）。github: GitHub CLI（gh）の入れ方とログイン */
export const UI_CATEGORIES: Record<string, string> = { github: 'GitHub' };
