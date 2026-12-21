/** 今のブランチの PR（core の forge.prStatus・forge.prCreate）。 */
export interface PullRequest {
  number: number;
  url: string;
  state: 'open' | 'draft' | 'merged' | 'closed';
}

/** PR を作るときの中身。 */
export interface NewPullRequest {
  title: string;
  body: string;
  draft: boolean;
  /** PR にするブランチ（省略すると今のブランチ）。確認に出したブランチを渡す */
  head?: string;
}

export const PR_STATE_LABEL: Record<PullRequest['state'], string> = { open: 'オープン', draft: 'ドラフト', merged: 'マージ済み', closed: 'クローズ済み' };

/** PR の本文の既定: 最初の指示と、紐付いた Issue を閉じる書き方（`Closes #N`）。 */
export function defaultPrBody(prompt: string, issues: number[]): string {
  return [prompt.trim(), issues.map((n) => `Closes #${n}`).join('\n')].filter(Boolean).join('\n\n');
}
