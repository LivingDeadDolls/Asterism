/** GitHub の Issue（タスク作成で選ぶ）。 */
export interface Issue {
  number: number;
  title: string;
  labels: string[];
  author: string;
  /** Issue の URL（取り込んだときに残す。同じ Issue から作ったタスクを見つけるのに使う） */
  url?: string;
  /** Issue の Development 欄に紐付いたブランチ */
  branches?: string[];
}
